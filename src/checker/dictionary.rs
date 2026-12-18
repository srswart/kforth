//! Specialize a checked body without reparsing source or sharing parameter storage.
use super::{Diagnostic, HashMap, Op, Span, Spanned, Word};

#[derive(Debug, Clone)]
pub struct Template<'a> {
    pub site: Span,
    pub slots: Vec<crate::syntax::Capture<'a>>,
}

#[derive(Debug, Clone)]
pub enum Origin<'a> {
    Source,
    Library,
    Template(Template<'a>),
    Generated {
        template: &'a str,
        definition: Span,
        invocation: Span,
        argument: Span,
        values: Vec<(&'a str, i32)>,
    },
}

#[derive(Default)]
pub(super) struct Budget {
    entries: usize,
    instructions: usize,
}

impl Budget {
    pub fn make<'a>(
        &mut self,
        name: Spanned<&'a str>,
        template: Spanned<&'a str>,
        argument: Spanned<crate::syntax::Parameter<'a>>,
        names: &HashMap<String, usize>,
        words: &[Word<'a>],
        captures: &mut super::Captures,
    ) -> Result<Word<'a>, Diagnostic> {
        let error = |reason| Diagnostic::new(template.span.clone(), reason);
        let index = *names
            .get(&template.value.to_ascii_lowercase())
            .ok_or_else(|| error("unknown template"))?;
        let source = words
            .get(index)
            .ok_or_else(|| error("make requires an earlier defining word"))?;
        let Origin::Template(spec) = &source.origin else {
            return Err(error("make requires a defining word"));
        };
        self.entries += 1;
        if self.entries > 256 {
            return Err(error("dictionary exceeds 256 generated words"));
        }
        self.instructions += source.instructions.len();
        if self.instructions > 16384 {
            return Err(error("generated code exceeds 16384 instructions"));
        }
        let integers = captures.resolve(&argument, spec.slots.len().max(1), names, words)?;
        let values = integers
            .iter()
            .enumerate()
            .map(|(id, &n)| (spec.slots.get(id).map_or("", |c| c.name.value), n))
            .collect();
        let mut word = source.clone();
        word.name = name.value;
        word.origin = Origin::Generated {
            template: source.name,
            definition: spec.site.clone(),
            invocation: name.span,
            argument: argument.span.clone(),
            values,
        };
        for inst in &mut word.instructions {
            if let Op::Parameter(id) = inst.op {
                inst.op = Op::Integer(integers[id]);
                inst.span = argument.span.clone();
            }
        }
        Ok(word)
    }
}
