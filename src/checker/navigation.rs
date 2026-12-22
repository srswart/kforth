//! Source-level word identities. Keep lexical lookup separate from the
//! concrete instructions produced for a successful specialization.
use super::{
    CheckedModule, Declaration, Form, Op, Origin, SequenceOp, Spanned, Token, Type, Value,
};
use crate::{
    Span,
    syntax::{Input, Namespaces, Parameter},
};
use std::{collections::BTreeMap, sync::LazyLock};

struct Symbol {
    path: String,
    kind: &'static str,
    effect: String,
    help: String,
    origins: Vec<Span>,
    available: usize,
}

impl Symbol {
    fn new(path: String, kind: &'static str, effect: String) -> Self {
        Self {
            path,
            kind,
            effect,
            help: String::new(),
            origins: vec![],
            available: 0,
        }
    }

    fn signature(&self) -> String {
        format!("{} ( {} )", self.path, self.effect)
    }
}

fn effect(inputs: impl Iterator<Item = Type>, outputs: impl Iterator<Item = Type>) -> String {
    inputs
        .map(|ty| ty.to_string())
        .chain(["--".to_owned()])
        .chain(outputs.map(|ty| ty.to_string()))
        .collect::<Vec<_>>()
        .join(" ")
}

static CORE: LazyLock<BTreeMap<String, Symbol>> = LazyLock::new(|| {
    let mut core = BTreeMap::new();
    for (name, effect, help) in super::primitives() {
        let mut symbol = Symbol::new(name.into(), "builtin", effect);
        symbol.help = help.into();
        core.insert(name.to_ascii_lowercase(), symbol);
    }
    for (w, _) in super::library_words() {
        let effect = effect(
            w.inputs.iter().map(|v| v.ty),
            w.output.into_iter().map(|v| v.ty),
        );
        core.insert(
            w.name.to_ascii_lowercase(),
            Symbol::new(w.path.clone(), "standard library", effect),
        );
    }
    core
});

pub(crate) struct Info {
    pub span: Span,
    pub description: String,
    pub origins: Vec<Span>,
}

struct Site {
    span: Span,
    key: Result<String, String>,
    concrete: Option<String>,
}

pub(crate) struct Index {
    scopes: Namespaces,
    symbols: BTreeMap<String, Symbol>,
    sites: BTreeMap<usize, Site>,
}

impl Index {
    pub fn declared(input: &Input<'_>) -> Result<Self, crate::Diagnostic> {
        let mut names = super::Names {
            scopes: input.names.clone(),
            ..Default::default()
        };
        super::index_definitions(&input.definitions, &super::STANDARD.words, &mut names)?;
        let mut index = Self {
            scopes: names.scopes,
            symbols: BTreeMap::new(),
            sites: BTreeMap::new(),
        };
        for (number, def) in input.definitions.iter().enumerate() {
            let path = input.names.path(&def.name);
            let key = path.to_ascii_lowercase();
            let kind = match &def.form {
                Form::Generic => "generic",
                Form::Template(_) => "template",
                Form::Make { .. } => "generated",
                Form::Compiler => "compiler word",
                Form::Enum(_) => "enum",
                Form::Record(_) => "record",
                Form::Sequence(_) => "collection",
                Form::Computed(_) => "constant",
                _ if input.goals.iter().any(|g| g.index == number) => "goal",
                _ => "word",
            };
            let output = match def.declaration.as_ref().map(|d| d.value) {
                Some(Declaration::Constant(_)) => Some(Type::I32),
                Some(Declaration::Variable(_)) => Some(Type::Cell),
                Some(Declaration::Buffer(_)) => Some(Type::BufferCell),
                None if matches!(def.form, Form::Computed(_)) => Some(Type::I32),
                _ => def.output.as_ref().map(|t| t.value),
            };
            let inputs = || def.inputs.iter().map(|v| v.value);
            let mut symbol = Symbol::new(path, kind, effect(inputs(), output.into_iter()));
            symbol.available = def.end.end;
            symbol.origins.push(def.name.span.clone());
            if let Form::Make { template, .. } = &def.form {
                index.reference(template.value, &template.span);
                let Some(recipe) = index
                    .lookup(template.value, &template.span)
                    .ok()
                    .flatten()
                    .filter(|s| s.kind == "template")
                else {
                    continue;
                };
                symbol.effect = recipe.effect.clone();
                symbol.origins.extend(recipe.origins.iter().cloned());
                symbol.help = format!("Generated from {}.", recipe.path);
            }
            let mut member = |name: &str, signature: String| {
                let mut field = Symbol::new(format!("{}.{name}", symbol.path), "member", signature);
                field.available = symbol.available;
                field.origins = symbol.origins.clone();
                index.symbols.insert(field.path.to_ascii_lowercase(), field);
            };
            match &def.form {
                Form::Enum(variants) => {
                    for v in variants {
                        member(v.name, effect(v.payload.into_iter(), output.into_iter()));
                    }
                }
                Form::Record(fields) => {
                    for (field, ty) in fields.iter().zip(inputs()) {
                        member(field, effect(output.into_iter(), [ty].into_iter()));
                    }
                    member("*", effect(output.into_iter(), inputs()));
                }
                Form::Sequence(item) => {
                    let owner = output.unwrap();
                    for &(name, method) in SequenceOp::methods(owner) {
                        if !method.needs_copy() || item.is_copy() {
                            member(
                                name,
                                effect(
                                    method.inputs(owner, *item).into_iter(),
                                    method.output(*item).into_iter(),
                                ),
                            );
                        }
                    }
                }
                Form::Make { argument, .. } | Form::Computed(argument) => {
                    if let Parameter::Staged(body) = &argument.value {
                        index.body(body);
                    }
                }
                _ => {}
            }
            index.sites.insert(
                def.name.span.start,
                Site {
                    span: def.name.span.clone(),
                    key: Ok(key.clone()),
                    concrete: None,
                },
            );
            index.body(&def.body);
            index.symbols.insert(key, symbol);
        }
        for goal in &input.goals {
            for case in &goal.cases {
                index.body(&case.actual);
            }
        }
        for law in &input.laws {
            index.body(&law.body);
        }
        Ok(index)
    }

    fn symbol(&self, key: &str) -> Option<&Symbol> {
        CORE.get(key).or_else(|| self.symbols.get(key))
    }

    // Reuse the compiler's source-position-sensitive import and shadowing rules.
    fn lookup(&self, name: &str, span: &Span) -> Result<Option<&Symbol>, String> {
        if let Some(builtin) = CORE.get(&name.to_ascii_lowercase()) {
            return Ok(Some(builtin));
        }
        let key = self.scopes.key(name, span).map_err(|e| e.message)?;
        let mut result = self.symbols.get(&key);
        if result.is_none_or(|s| s.kind == "member")
            && let Some((base, member)) = name.split_once('.')
        {
            let owner = self.scopes.key(base, span).map_err(|e| e.message)?;
            result = self
                .symbols
                .get(&format!("{owner}.{}", member.to_ascii_lowercase()))
                .filter(|s| s.kind == "member");
        }
        Ok(result.filter(|s| s.available <= span.start))
    }

    /// Offer an edit for an incomplete qualifier without inventing a binding.
    pub fn incomplete(&mut self, span: Span) {
        self.sites.insert(
            span.start,
            Site {
                span,
                key: Err(String::new()),
                concrete: None,
            },
        );
    }

    fn reference(&mut self, name: &str, span: &Span) {
        let key = match self.lookup(name, span) {
            Ok(Some(symbol)) => Ok(symbol.path.to_ascii_lowercase()),
            Ok(None) => Err(String::new()),
            Err(message) => Err(message),
        };
        self.sites.insert(
            span.start,
            Site {
                span: span.clone(),
                key,
                concrete: None,
            },
        );
    }

    fn body(&mut self, tokens: &[Spanned<Token<'_>>]) {
        for token in tokens {
            match &token.value {
                Token::Word(name) | Token::Quote(name) => self.reference(name, &token.span),
                Token::Match { arms, .. } => {
                    for arm in arms {
                        self.reference(arm.variant.value, &arm.variant.span);
                        self.body(&arm.body);
                    }
                }
                Token::If(branch) => {
                    self.body(&branch.when_true);
                    self.body(&branch.when_false);
                }
                Token::Loop(block) => {
                    self.body(&block.test);
                    if let Some(arm) = &block.while_body {
                        self.body(&arm.value);
                    }
                }
                Token::Fragment(body) => self.body(body),
                _ => {}
            }
        }
    }

    pub fn checked(&mut self, module: &CheckedModule<'_>) {
        for word in module.words() {
            // A generated copy reuses the recipe's spans, except for substituted arguments.
            if let Origin::Generated {
                definition,
                invocation,
                ..
            } = &word.origin
            {
                if let Some(symbol) = self.symbols.get_mut(&word.path.to_ascii_lowercase()) {
                    symbol.origins = vec![invocation.clone(), definition.clone()];
                }
                continue;
            }
            for inst in &word.instructions {
                let Some(site) = self.sites.get_mut(&inst.span.start) else {
                    continue;
                };
                let Ok(key) = &mut site.key else { continue };
                if self
                    .symbols
                    .get(key)
                    .is_some_and(|s| s.kind == "compiler word")
                {
                    // Every instruction in an inlined recipe has the caller's single span.
                    continue;
                }
                match inst.op {
                    Op::Call(id) | Op::Quote(id) => {
                        let target = &module.linked_words()[id];
                        *key = target.path.to_ascii_lowercase();
                        if matches!(inst.op, Op::Quote(_)) {
                            continue;
                        }
                    }
                    Op::Integer(_) | Op::Text(_) | Op::Parameter(_) | Op::Splice(_) => continue,
                    _ => {}
                }
                if self
                    .symbols
                    .get(key)
                    .is_some_and(|s| s.origins.first() == Some(&inst.span))
                {
                    continue;
                }
                // The IR records a return-stack read as a dependency. Only
                // values consumed on the data stack belong left of "--".
                let inputs = match inst.op {
                    Op::PeekReturn | Op::FromReturn => &[][..],
                    _ => inst.inputs.as_slice(),
                };
                site.concrete = Some(checked_effect(inputs, &inst.outputs));
            }
        }
    }

    fn at(&self, byte: usize) -> Option<&Site> {
        self.sites.range(..=byte).next_back().map(|(_, site)| site)
    }

    pub fn info(&self, byte: usize) -> Option<Info> {
        let site = self.at(byte).filter(|s| s.span.contains(&byte))?;
        let span = site.span.clone();
        let key = match &site.key {
            Ok(key) => key,
            Err(message) if message.starts_with("ambiguous") => {
                return Some(Info {
                    span,
                    description: message.clone(),
                    origins: vec![],
                });
            }
            Err(_) => return None,
        };
        let sym = self.symbol(key)?;
        let signature = match &site.concrete {
            Some(concrete) => format!("{} {concrete}", sym.path),
            None => format!("{} · declared", sym.signature()),
        };
        let mut description = format!("{signature}\n{}", sym.kind);
        if !sym.help.is_empty() {
            description.push_str(" · ");
            description.push_str(&sym.help);
        }
        Some(Info {
            span,
            description,
            origins: sym.origins.clone(),
        })
    }

    pub fn replacement(&self, byte: usize) -> Option<Span> {
        Some(self.at(byte).filter(|s| byte <= s.span.end)?.span.clone())
    }

    pub fn choices(&self, prefix: &str, at: usize) -> BTreeMap<String, String> {
        let prefix = prefix.to_ascii_lowercase();
        let mut choices = BTreeMap::new();
        let mut offer = |name: &str, s: &Symbol| {
            if name.to_ascii_lowercase().starts_with(&prefix)
                && self
                    .lookup(name, &(at..at))
                    .ok()
                    .flatten()
                    .is_some_and(|found| found.path == s.path)
            {
                choices.insert(name.to_owned(), s.signature());
            }
        };
        for s in CORE.values().chain(self.symbols.values()) {
            if s.available > at || s.kind == "template" {
                continue;
            }
            offer(&s.path, s);
            if let Some((_, short)) = s.path.split_once("::") {
                offer(short, s);
            }
        }
        choices
    }
}

fn checked_effect(args: &[Value], outputs: &[Value]) -> String {
    let signature = effect(args.iter().map(|v| v.ty), outputs.iter().map(|v| v.ty));
    let mut text = format!("( {signature} )");
    for (i, value) in args.iter().enumerate() {
        if args[..i].iter().any(|v| v.ty == value.ty) {
            continue;
        }
        let action = match value.ty {
            Type::Shared(_) => "a shared borrow",
            Type::Exclusive(_) => "an exclusive borrow",
            ty if ty.is_copy() => "copyable",
            _ => "move-only",
        };
        text.push_str(&format!("\n{} is {action}.", value.ty));
    }
    for value in outputs {
        if value.ty.resource().is_some() && !value.ty.is_copy() {
            text.push_str(&format!("\nReturns owned {}.", value.ty));
        }
    }
    text
}
