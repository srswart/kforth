//! Private test IR. Probe indices address independent expressions, never words
//! that a source program can call, export or quote.
use super::*;

#[derive(Debug)]
pub enum Assertion {
    Assert { actual: usize, expected: usize },
    ExpectTrap { actual: usize },
}

#[derive(Debug)]
pub struct Case {
    pub name: String,
    pub span: Span,
    pub assertion: Assertion,
}

#[derive(Debug)]
pub(crate) struct Probe<'a> {
    pub fields: Vec<Value>,
    pub instructions: Vec<Instruction<'a>>,
    pub outputs: Vec<Value>,
}

#[derive(Debug)]
pub struct Law {
    pub name: String,
    pub span: Span,
    pub assumption: Option<usize>,
    pub body: usize,
    pub width: usize,
}

#[derive(Default, Debug)]
pub(crate) struct Suite<'a> {
    cases: Vec<Case>,
    pub laws: Vec<Law>,
    pub probes: Vec<Probe<'a>>,
    pub helpers: Vec<Word<'a>>,
}

impl<'a> CheckedModule<'a> {
    pub fn laws(&self) -> &[Law] {
        &self.suite.laws
    }
    pub fn has_tests(&self) -> bool {
        !self.cases().is_empty() || !self.laws().is_empty()
    }
    pub fn cases(&self) -> &[Case] {
        &self.suite.cases
    }

    pub fn probe_arities(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.suite.probes.iter().map(|p| p.outputs.len())
    }

    pub(crate) fn test_words(&self) -> Vec<Word<'a>> {
        self.words
            .iter()
            .chain(&self.suite.helpers)
            .cloned()
            .collect()
    }

    pub(super) fn check_tests(
        &mut self,
        tests: Vec<crate::syntax::Test<'a>>,
        laws: Vec<Definition<'a>>,
        names: &Names,
    ) -> Result<(), Diagnostic> {
        let mut seen = std::collections::HashSet::new();
        let mut budget = dictionary::Budget::default();
        budget.base = self.words.len();
        for test in tests {
            let name = names.scopes.path(&test.name);
            if !seen.insert(name.to_ascii_lowercase()) {
                return Err(Diagnostic::new(test.name.span, "duplicate test name"));
            }
            for case in test.cases {
                let mut lower = |tokens: &[Spanned<Token<'a>>], end: &Span| {
                    let (instructions, outputs) = check_body(
                        &name,
                        &[],
                        tokens,
                        end,
                        names,
                        &self.words,
                        Some(DefinitionContext {
                            spec: None,
                            template: None,
                            budget: &mut budget,
                            prompt: false,
                        }),
                    )?;
                    for &v in &outputs {
                        require_type(v, Type::I32, end)?;
                    }
                    let id = self.suite.probes.len();
                    self.suite.probes.push(Probe {
                        fields: vec![],
                        instructions,
                        outputs,
                    });
                    Ok::<_, Diagnostic>(id)
                };
                let actual = lower(&case.actual, &case.arrow)?;
                let assertion = if let Some(tokens) = case.expected {
                    let expected = lower(&tokens, &(case.span.end - 2..case.span.end))?;
                    let probes = &self.suite.probes;
                    let found = probes[actual].outputs.len();
                    let want = probes[expected].outputs.len();
                    if found != want {
                        return Err(Diagnostic::new(
                            case.arrow,
                            format!(
                                "assertion arity mismatch in `{name}`: expected {want} integers, found {found}"
                            ),
                        ));
                    }
                    Assertion::Assert { actual, expected }
                } else {
                    Assertion::ExpectTrap { actual }
                };
                self.suite.cases.push(Case {
                    name: name.clone(),
                    span: case.span,
                    assertion,
                });
            }
        }
        self.check_laws(laws, names, &mut budget, &mut seen)?;
        self.suite.helpers = budget.instances;
        Ok(())
    }
}
