//! Lexical imports are properties of source locations. Rechecking an old
//! generic body must use its original scope, even when the caller has added uses.
use super::{Diagnostic, Parser, Span, Spanned, records::label};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug)]
struct Symbol {
    path: String,
    public: bool,
    start: usize,
}

#[derive(Clone, Debug, Default)]
struct Scope {
    imports: Vec<(usize, String)>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Namespaces {
    // A proposed body has its own byte range but the declaration's scope.
    pub(crate) candidate: Option<(usize, Span)>,
    // An empty module name is the root. Only transitions need a source offset.
    sections: BTreeMap<usize, String>,
    modules: HashMap<String, Scope>,
    symbols: HashMap<String, Symbol>,
}

fn path(module: &str, name: &str) -> String {
    if module.is_empty() {
        name.to_string()
    } else {
        format!("{module}::{name}")
    }
}

impl<'a> Parser<'a> {
    pub(super) fn module_name(&mut self) -> Result<Spanned<&'a str>, Diagnostic> {
        let name = self.name()?;
        label(&name)?;
        Ok(name)
    }
}

impl Namespaces {
    pub(super) fn resume(&self) -> Self {
        let mut next = self.clone();
        next.sections.clear();
        for scope in next.modules.values_mut() {
            for (offset, _) in &mut scope.imports {
                *offset = 0;
            }
        }
        for symbol in next.symbols.values_mut() {
            symbol.start = 0;
        }
        next
    }

    fn owner(&self, at: usize) -> &str {
        self.sections
            .range(..=at)
            .next_back()
            .map_or("", |(_, m)| m)
    }

    pub(super) fn inside(&self) -> bool {
        !self.owner(usize::MAX).is_empty()
    }

    fn imports(&self, owner: &str, at: usize) -> impl Iterator<Item = &str> {
        self.modules
            .get(&owner.to_ascii_lowercase())
            .into_iter()
            .flat_map(|s| &s.imports)
            .take_while(move |(start, _)| *start <= at)
            .map(|(_, m)| m.as_str())
    }

    pub(crate) fn path(&self, name: &Spanned<&str>) -> String {
        path(self.owner(name.span.start), name.value)
    }

    pub(super) fn declare(&mut self, name: &Spanned<&str>, public: bool) {
        let path = self.path(name);
        self.symbols.insert(
            path.to_ascii_lowercase(),
            Symbol {
                path,
                public,
                start: name.span.start,
            },
        );
    }

    /// Imported module labels in the caller, including its inline modules.
    pub(crate) fn imports_after(&self, offset: usize) -> impl Iterator<Item = (Span, &str)> {
        self.modules
            .values()
            .flat_map(|scope| &scope.imports)
            .filter(move |(end, _)| *end > offset)
            .map(|(end, name)| (end - name.len()..*end, name.as_str()))
    }

    pub(crate) fn has_root(&self, name: &str) -> bool {
        self.symbols.contains_key(name)
    }

    pub(crate) fn visible(&self, name: &str) -> bool {
        let Some((module, _)) = name.split_once("::") else {
            return true;
        };
        let base = name.split_once('.').map_or(name, |(base, _)| base);
        self.imports("", usize::MAX)
            .any(|m| m.eq_ignore_ascii_case(module))
            && self
                .symbols
                .get(&name.to_ascii_lowercase())
                .or_else(|| self.symbols.get(&base.to_ascii_lowercase()))
                .is_some_and(|s| s.public)
    }

    /// Match call lookup at the prompt. A dot can belong to an ordinary
    /// Forth name, so try the complete spelling before a field projection.
    pub(crate) fn inspection_key(&self, spelling: &str) -> Result<String, Diagnostic> {
        let end = usize::MAX..usize::MAX;
        let key = self.key(spelling, &end)?;
        if !self.symbols.contains_key(&key)
            && let Some((base, field)) = spelling.split_once('.')
        {
            return Ok(format!("{}.{field}", self.key(base, &end)?));
        }
        Ok(key)
    }

    /// Return a canonical lookup key. Keep a missing local key for forward
    /// call diagnostics. Imported names can never fall through to the root.
    pub(crate) fn key(&self, name: &str, site: &Span) -> Result<String, Diagnostic> {
        let site = match &self.candidate {
            Some((base, anchor)) if site.start >= *base => anchor,
            _ => site,
        };
        let owner = self.owner(site.start);
        let name = name.to_ascii_lowercase();
        if let Some((module, _)) = name.split_once("::") {
            if !owner.eq_ignore_ascii_case(module) {
                if !self.imports(owner, site.start).any(|m| m == module) {
                    return Err(Diagnostic::new(
                        site.clone(),
                        format!(
                            "expected a word in scope, module {module} requires `use: {module}`"
                        ),
                    ));
                }
                if let Some(s) = self.symbols.get(&name)
                    && !s.public
                {
                    return Err(Diagnostic::new(
                        site.clone(),
                        format!("private word or type `{}`", s.path),
                    ));
                }
            }
            return Ok(name);
        }
        let local = path(&owner.to_ascii_lowercase(), &name);
        if self
            .symbols
            .get(&local)
            .is_some_and(|s| s.start <= site.start)
        {
            return Ok(local);
        }
        let mut candidates = self
            .imports(owner, site.start)
            .filter_map(|m| self.symbols.get(&path(m, &name)))
            .filter(|s| s.public)
            .map(|s| s.path.as_str())
            .collect::<Vec<_>>();
        match candidates.as_slice() {
            [] => Ok(local),
            [one] => Ok(one.to_ascii_lowercase()),
            _ => {
                candidates.sort_unstable();
                Err(Diagnostic::new(
                    site.clone(),
                    format!("ambiguous name, qualify with {}", candidates.join(" or ")),
                ))
            }
        }
    }

    pub(super) fn directive(
        &mut self,
        parser: &mut Parser<'_>,
        first: &Spanned<&str>,
    ) -> Result<bool, Diagnostic> {
        match first.value.to_ascii_lowercase().as_str() {
            "module:" => {
                if self.inside() {
                    return Err(Diagnostic::new(
                        first.span.clone(),
                        "nested modules are not supported",
                    ));
                }
                let module = parser.module_name()?;
                let key = module.value.to_ascii_lowercase();
                if self.modules.insert(key, Scope::default()).is_some() {
                    return Err(Diagnostic::new(
                        module.span,
                        format!("duplicate module `{}`", module.value),
                    ));
                }
                self.sections
                    .insert(parser.offset, module.value.to_string());
            }
            ";module" => {
                if !self.inside() {
                    return Err(Diagnostic::new(first.span.clone(), "unexpected ;module"));
                }
                self.sections.insert(parser.offset, String::new());
            }
            "use:" => {
                let module = parser.module_name()?;
                let key = module.value.to_ascii_lowercase();
                let owner = self.owner(first.span.start);
                if owner.eq_ignore_ascii_case(&key) {
                    return Err(Diagnostic::new(
                        module.span,
                        format!("import cycle: {owner} -> {owner}"),
                    ));
                }
                if !self.modules.contains_key(&key) {
                    let from = if owner.is_empty() { "root" } else { owner };
                    return Err(Diagnostic::new(
                        module.span,
                        format!("missing module: {from} -> {}", module.value),
                    ));
                }
                let owner = owner.to_ascii_lowercase();
                let imports = &mut self.modules.entry(owner).or_default().imports;
                if !imports.iter().any(|(_, m)| *m == key) {
                    imports.push((parser.offset, key));
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

pub(crate) struct LibraryHeader<'a> {
    pub name: Spanned<&'a str>,
    pub imports: Vec<Spanned<&'a str>>,
}

/// Scan a supplied file with the language lexer. Only the header is needed
/// for dependency ordering. Type and body checks follow on the ordered input.
pub(crate) fn library_header(source: &str) -> Result<LibraryHeader<'_>, Diagnostic> {
    let mut parser = Parser { source, offset: 0 };
    let open = parser.next()?;
    if !open.value.eq_ignore_ascii_case("module:") {
        return Err(Diagnostic::new(
            open.span,
            "a library must start with module:",
        ));
    }
    let module = parser.module_name()?;
    let mut imports = Vec::new();
    let mut header = true;
    loop {
        let token = parser.next()?;
        match token.value.to_ascii_lowercase().as_str() {
            "" => {
                return Err(Diagnostic::new(
                    token.span,
                    "expected ;module at end of library",
                ));
            }
            ";module" => {
                let tail = parser.next()?;
                if !tail.value.is_empty() {
                    return Err(Diagnostic::new(
                        tail.span,
                        "supply exactly one module per library file",
                    ));
                }
                return Ok(LibraryHeader {
                    name: module,
                    imports,
                });
            }
            "use:" => {
                if !header {
                    return Err(Diagnostic::new(
                        token.span,
                        "put library imports before its definitions",
                    ));
                }
                let target = parser.module_name()?;
                imports.push(target);
            }
            _ => header = false,
        }
    }
}
