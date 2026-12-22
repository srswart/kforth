//! Resolve goals once against the declaration scope. Assumed signatures are
//! private to this pass. They must never reach a runner or ordinary compilation.
use super::*;
use crate::syntax::{
    Input, Test,
    goals::{self, Goal},
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Program<'a> {
    pub source: &'a str,
    pub input: Input<'a>,
    pub plans: Vec<Plan>,
}

pub(crate) struct Plan {
    pub laws: Vec<usize>,
    pub vocab: BTreeMap<String, String>,
}

type Ids = BTreeSet<usize>;
fn reach(code: &[Instruction<'_>], words: &[Word<'_>]) -> Ids {
    let mut ids = Ids::new();
    let mut pending = vec![code];
    while let Some(body) = pending.pop() {
        for i in body {
            if let Op::Call(id) | Op::Quote(id) = i.op
                && ids.insert(id)
            {
                pending.push(&words[id].instructions);
            }
        }
    }
    ids
}

fn analyze<'a>(
    mut input: Input<'a>,
    selected: Option<usize>,
) -> Result<CheckedModule<'a>, Diagnostic> {
    let mut tests = vec![];
    for g in input.goals {
        let def = &mut input.definitions[g.index];
        if selected != Some(g.index) {
            def.spec.assumed = Some(def.output.as_ref().map(|o| o.value));
        }
        if selected.is_none_or(|id| id == g.index) && !g.cases.is_empty() {
            tests.push(Test {
                name: def.name.clone(),
                cases: g.cases,
            });
        }
    }
    let mut names = Names {
        scopes: input.names,
        ..Names::default()
    };
    let mut module = lower_with(
        input.definitions,
        &mut Captures::default(),
        &mut dictionary::Budget::default(),
        &mut names,
    )?;
    // At declaration time, check the entire file. During a proposal only
    // the selected examples and linked laws may influence acceptance.
    if selected.is_none() {
        tests.extend(input.tests);
    }
    module.check_tests(tests, input.laws, &names)?;
    Ok(module)
}

pub(crate) fn inspect(source: &str) -> Result<Program<'_>, Diagnostic> {
    let input = crate::syntax::parse_input(source, false)?;
    if let Some(t) = input.expression.first() {
        return Err(Diagnostic::new(
            t.span.clone(),
            "expected a word definition",
        ));
    }
    let mut plans = vec![];
    if !input.goals.is_empty() {
        if source.len() > 1024 * 1024 {
            return Err(Diagnostic::new(
                input.goals[0].start.clone(),
                "goal source exceeds 1 MiB",
            ));
        }

        if input.goals.len() > 64 {
            return Err(Diagnostic::new(
                input.goals[64].start.clone(),
                "exceeds 64 goals",
            ));
        }
        let module = analyze(input.clone(), None)?;
        let words = module.test_words();
        let ids: Ids = input.goals.iter().map(|g| g.index).collect();
        let mut cases = module.cases().iter();
        for g in &input.goals {
            let site = &input.definitions[g.index].name.span;
            if !reach(&words[g.index].instructions, &words).is_disjoint(&ids) {
                return Err(Diagnostic::new(
                    site.clone(),
                    "goal clauses cannot depend on another goal",
                ));
            }
            for _ in &g.cases {
                let case = cases.next().unwrap();
                let (actual, expected) = match case.assertion {
                    Assertion::Assert { actual, expected } => (actual, Some(expected)),
                    Assertion::ExpectTrap { actual } => (actual, None),
                };
                let refs = |p: usize| reach(&module.suite.probes[p].instructions, &words);
                if refs(actual).intersection(&ids).copied().collect::<Vec<_>>() != [g.index]
                    || expected.is_some_and(|e| !refs(e).is_disjoint(&ids))
                {
                    return Err(Diagnostic::new(
                        case.span.clone(),
                        "example must call only its goal and use an independent expectation",
                    ));
                }
            }
            let vocab = vocabulary(&input, g, &words, &ids)?;
            plans.push(Plan {
                laws: vec![],
                vocab,
            });
        }
        for (i, law) in module.laws().iter().enumerate() {
            let calls = |p: usize| reach(&module.suite.probes[p].instructions, &words);
            if law.assumption.is_some_and(|a| !calls(a).is_disjoint(&ids)) {
                return Err(Diagnostic::new(
                    law.span.clone(),
                    "goal-dependent assumption",
                ));
            }
            let refs = calls(law.body);
            let mut owners = input
                .goals
                .iter()
                .enumerate()
                .filter(|(_, g)| refs.contains(&g.index));
            if let Some((j, _)) = owners.next() {
                if owners.next().is_some() {
                    return Err(Diagnostic::new(
                        law.span.clone(),
                        "ambiguous law references multiple goals",
                    ));
                }
                plans[j].laws.push(i);
            }
        }
    }
    Ok(Program {
        source,
        input,
        plans,
    })
}

// A lexical restriction names callable surface words. Their implementation
// may use other primitives but cannot smuggle in additional authority.
fn allowed(id: usize, g: &Goal<'_>, words: &[Word<'_>], goals: &Ids) -> bool {
    let w = &words[id];
    if goals.contains(&id)
        || !matches!(
            w.origin,
            Origin::Source | Origin::Library | Origin::Record(_)
        )
        || matches!(
            w.declaration,
            Some(Declaration::Variable(_) | Declaration::Buffer(_))
        )
    {
        return false;
    }
    if contracts::pure(&w.instructions, words, None).is_err() {
        return false;
    }
    let mut refs = reach(&w.instructions, words);
    refs.insert(id);
    refs.iter().all(|&n| {
        !goals.contains(&n)
            && (n < g.index
                || matches!(
                    words[n].origin,
                    Origin::Library | Origin::Instance | Origin::Quotation
                ))
            && !matches!(
                words[n].origin,
                Origin::Generated { .. }
                    | Origin::Computed(_)
                    | Origin::Compiler(_)
                    | Origin::Template(_)
            )
            && (g.loops.is_some()
                || !words[n]
                    .instructions
                    .iter()
                    .any(|i| matches!(i.op, Op::Begin { .. })))
    })
}

fn vocabulary(
    input: &Input<'_>,
    g: &Goal<'_>,
    words: &[Word<'_>],
    ids: &Ids,
) -> Result<BTreeMap<String, String>, Diagnostic> {
    let mut all = BTreeMap::new();
    for (name, effect, _) in primitives() {
        let op = builtin(name).unwrap();
        if contracts::reviewed(op) {
            all.insert(name.to_ascii_lowercase(), effect);
        }
    }
    let site = &input.definitions[g.index].name.span;
    for (id, w) in words.iter().enumerate() {
        if !allowed(id, g, words, ids) {
            continue;
        }
        let key = w.path.to_ascii_lowercase();
        let desc = format!(
            "{} ( {} -- {} )",
            key,
            w.inputs
                .iter()
                .map(|v| v.ty.to_string())
                .collect::<Vec<_>>()
                .join(" "),
            w.output.map(|v| v.ty.to_string()).unwrap_or_default()
        );
        for label in [w.name, &w.path] {
            if matches!(w.origin, Origin::Library)
                || input.names.key(label, site).is_ok_and(|k| k == key)
            {
                let label = label.to_ascii_lowercase();
                all.insert(label.clone(), desc.clone());
                // Selectors are resolved by records::projection, without dictionary IDs.
                if let Origin::Record(fields) = &w.origin {
                    let outputs = w
                        .inputs
                        .iter()
                        .map(|v| v.ty.to_string())
                        .collect::<Vec<_>>();
                    for (field, ty) in fields.iter().zip(&outputs) {
                        let name = format!("{label}.{}", field.to_ascii_lowercase());
                        all.insert(name, format!("( {key} -- {ty} )"));
                    }
                    all.insert(
                        format!("{label}.*"),
                        format!("( {key} -- {} )", outputs.join(" ")),
                    );
                }
            }
        }
    }
    if g.using.is_empty() {
        return Ok(all);
    }
    let mut selected = BTreeMap::new();
    for t in &g.using {
        let key = t.value.to_ascii_lowercase();
        let effect = all.get(&key).ok_or_else(|| {
            Diagnostic::new(
                t.span.clone(),
                format!("unavailable or unsafe goal word `{key}`"),
            )
        })?;
        if selected.insert(key, effect.clone()).is_some() {
            return Err(Diagnostic::new(t.span.clone(), "duplicate goal word"));
        }
    }
    Ok(selected)
}

pub(crate) const MAX_WORDS: usize = 24;
pub(crate) fn shape<'a>(
    body: &'a str,
    plan: &Plan,
    g: &Goal<'_>,
) -> Result<(Vec<Spanned<Token<'a>>>, usize), Diagnostic> {
    let tokens = goals::body(body)?;
    let parser = crate::syntax::goals::lexemes(body)?;
    if parser.len() > MAX_WORDS {
        return Err(Diagnostic::new(
            parser[MAX_WORDS].span.clone(),
            "candidate exceeds 24 tokens",
        ));
    }
    for t in &parser {
        let name = t.value.to_ascii_lowercase();
        let control = matches!(name.as_str(), "if" | "else" | "then" | "'")
            || (g.loops.is_some()
                && matches!(name.as_str(), "begin" | "while" | "repeat" | "until"));
        if !(control
            || name.parse::<i32>().is_ok()
            || crate::syntax::literal(t.value).is_some()
            || plan.vocab.contains_key(&name))
        {
            return Err(Diagnostic::new(
                t.span.clone(),
                format!("outside frozen vocabulary: {name}"),
            ));
        }
    }
    if parser
        .iter()
        .filter_map(|t| crate::syntax::literal(t.value))
        .map(str::len)
        .sum::<usize>()
        > 512
    {
        return Err(Diagnostic::new(
            0..body.len(),
            "literal budget exceeds 512 bytes",
        ));
    }
    Ok((tokens, parser.len()))
}

impl Program<'_> {
    pub(crate) fn candidate<'b>(
        &'b self,
        n: usize,
        body: &'b str,
    ) -> Result<CheckedModule<'b>, Diagnostic> {
        let g = &self.input.goals[n];
        let plan = &self.plans[n];
        let (mut parts, _) = shape(body, plan, g)?;
        // Scope lookup must use the declaration's location, never a candidate offset.
        let mut input = self.input.clone();
        let def = &mut input.definitions[g.index];
        let offset = self.source.len() + 1;
        input.names.candidate = Some((offset, def.name.span.clone()));
        map_sites(&mut parts, &|s| offset + s.start..offset + s.end);
        def.end = offset + body.len()..offset + body.len();
        def.body = parts;
        input.laws = plan
            .laws
            .iter()
            .map(|&id| self.input.laws[id].clone())
            .collect();
        let mut module = analyze(input, Some(g.index))?;
        let words = module.test_words();
        contracts::pure(&words[g.index].instructions, &words, None)?;
        let ids = self
            .input
            .goals
            .iter()
            .filter(|x| x.index != g.index)
            .map(|x| x.index)
            .collect();
        let mut live = Ids::new();
        for probe in &module.suite.probes {
            live.extend(reach(&probe.instructions, &words));
        }
        if !live.is_disjoint(&ids) {
            return Err(Diagnostic::new(
                def_site(self, n),
                "another goal is reachable",
            ));
        }
        // Retain table indices, but drop unrelated code and assumed signatures
        // before compiling a private harness for this one goal.
        for (id, w) in module.words.iter_mut().enumerate() {
            if !live.contains(&id)
                && !matches!(
                    w.origin,
                    Origin::Record(_) | Origin::Sequence(_) | Origin::Enum(_)
                )
            {
                w.instructions.clear();
                w.inputs.clear();
                w.output = None;
                w.exported = false;
            }
        }
        Ok(module)
    }
}

fn def_site(p: &Program<'_>, n: usize) -> Span {
    p.input.definitions[p.input.goals[n].index]
        .name
        .span
        .clone()
}

pub(crate) fn locate(tokens: &mut [Spanned<Token<'_>>], site: &Span) {
    map_sites(tokens, &|_| site.clone());
}
fn map_sites(tokens: &mut [Spanned<Token<'_>>], map: &impl Fn(&Span) -> Span) {
    for t in tokens {
        t.span = map(&t.span);
        match &mut t.value {
            Token::Match { arms, end } => {
                *end = map(end);
                for arm in arms {
                    arm.variant.span = map(&arm.variant.span);
                    map_sites(&mut arm.body, map);
                }
            }
            Token::If(b) => {
                map_sites(&mut b.when_true, map);
                map_sites(&mut b.when_false, map);
                b.end = map(&b.end);
                if let Some(s) = &mut b.otherwise {
                    *s = map(s);
                }
            }
            Token::Loop(b) => {
                map_sites(&mut b.test, map);
                if let Some(w) = &mut b.while_body {
                    w.span = map(&w.span);
                    map_sites(&mut w.value, map);
                }
                b.end = map(&b.end);
            }
            _ => {}
        }
    }
}
