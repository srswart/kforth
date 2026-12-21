//! A typed slot is optional on ordinary words. Names never enter the dictionary.
use super::*;

#[derive(Clone, Debug, Default)]
pub struct Specification<'a> {
    // Only the private goal checker can assume an unresolved signature.
    pub(crate) assumed: Option<Option<Type>>,
    pub slots: Vec<(usize, Spanned<&'a str>)>,
    pub clauses: Vec<Clause<'a>>,
}

#[derive(Clone, Debug)]
pub struct Clause<'a> {
    pub opener: Spanned<&'a str>,
    pub body: Vec<Spanned<Token<'a>>>,
    pub end: Span,
}

pub(super) fn reserved(name: &str) -> bool {
    [
        "goal:",
        "using:",
        "loops:",
        "law:",
        "requires{",
        "ensures{",
        "assume{",
    ]
    .iter()
    .any(|s| name.eq_ignore_ascii_case(s))
}

impl<'a> Parser<'a> {
    pub(super) fn typed_effect(
        &mut self,
        records: &Records,
        spec: &mut Specification<'a>,
    ) -> Result<Effect, Diagnostic> {
        let mut inputs = Vec::new();
        let mut result = false;
        loop {
            let first = self.next()?;
            match first.value {
                "--" if !result => {
                    result = true;
                    continue;
                }
                ")" if result => {
                    return Ok(Effect {
                        inputs,
                        output: None,
                    });
                }
                "" | ")" => {
                    return Err(Diagnostic::new(first.span, "expected `--` in stack effect"));
                }
                _ => {}
            }
            let ty = match first.clone().ty(records) {
                Ok(ty) => ty,
                Err(error) if identifier(first.value) && !reserved(first.value) => {
                    let ty = self.next()?.ty(records).map_err(|_| error)?;
                    spec.slots.push((inputs.len(), first));
                    ty
                }
                Err(error) => return Err(error),
            };
            if result {
                self.next()?.expect(")")?;
                return Ok(Effect {
                    inputs,
                    output: Some(ty),
                });
            }
            inputs.push(ty);
        }
    }

    pub(super) fn clauses(
        &mut self,
        spec: &mut Specification<'a>,
        law: bool,
        interactive: bool,
    ) -> Result<(), Diagnostic> {
        loop {
            let saved = self.offset;
            let opener = self.next()?;
            let rank = match opener.value.to_ascii_lowercase().as_str() {
                "requires{" if !law => 0,
                "ensures{" if !law => 1,
                "assume{" if law => 0,
                _ => {
                    self.offset = saved;
                    return Ok(());
                }
            };
            if spec
                .clauses
                .iter()
                .any(|c| rank == 0 || c.opener.value.eq_ignore_ascii_case(opener.value))
            {
                return Err(Diagnostic::new(
                    opener.span,
                    "duplicate or misplaced clause",
                ));
            }
            let mut body = vec![];
            let end = loop {
                let t = self.next()?;
                match t.value {
                    "}" => break t.span,
                    "" | ";" => {
                        return Err(Diagnostic::new(
                            if interactive && t.value.is_empty() {
                                t.span
                            } else {
                                opener.span
                            },
                            "unclosed clause, expected `}`",
                        ));
                    }
                    _ => body.push(self.instruction(t, 0)?),
                }
            };
            spec.clauses.push(Clause { opener, body, end });
        }
    }
}
