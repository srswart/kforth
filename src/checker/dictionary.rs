//! Specialize a checked body without reparsing source or sharing parameter storage.
use super::{Diagnostic, Op, Span, Spanned, Word};

#[derive(Debug, Clone)]
pub struct Template<'a> {
    pub site: Span,
    pub slots: Vec<crate::syntax::Capture<'a>>,
}

#[derive(Debug, Clone)]
pub enum Captured {
    Integer(i32),
    Code(Span),
}

#[derive(Debug, Clone)]
pub enum Origin<'a> {
    Generic(Box<crate::syntax::Definition<'a>>),
    Instance,
    Sequence(crate::syntax::Type),
    Enum(Vec<crate::syntax::Variant<'a>>),
    Record(Vec<&'a str>),
    Source,
    Computed(i32),
    Quotation,
    Compiler(usize),
    Library,
    Template(Template<'a>),
    Generated {
        template: &'a str,
        definition: Span,
        invocation: Span,
        argument: Span,
        values: Vec<(&'a str, Captured)>,
    },
}

#[derive(Default)]
pub(super) struct Budget<'a> {
    pub(super) bindings: [Option<crate::syntax::Type>; 3],
    pub(super) instances: Vec<Word<'a>>,
    pub(super) base: usize,
    pub(super) tokens: Vec<(usize, usize)>,
    depth: usize,
    entries: usize,
    instructions: usize,
}

impl<'a> Budget<'a> {
    // Control bodies and newly specialized words recurse on the same host stack.
    pub(super) fn enter(&mut self, site: &Span) -> Result<(), Diagnostic> {
        if self.depth >= 32 {
            return Err(Diagnostic::new(
                site.clone(),
                "combined control and generic specialization depth exceeds 32",
            ));
        }
        self.depth += 1;
        Ok(())
    }

    pub(super) fn leave(&mut self) {
        self.depth -= 1;
    }

    pub fn make(
        &mut self,
        name: Spanned<&'a str>,
        template: Spanned<&'a str>,
        argument: Spanned<crate::syntax::Parameter<'a>>,
        names: &super::Names,
        words: &[Word<'a>],
        captures: &mut super::Captures,
    ) -> Result<(Word<'a>, Vec<Word<'a>>), Diagnostic> {
        let error = |reason| Diagnostic::new(template.span.clone(), reason);
        let index = names
            .get(template.value, &template.span)?
            .ok_or_else(|| error("unknown template"))?;
        let source = words
            .get(index)
            .ok_or_else(|| error("make requires an earlier defining word"))?;
        let Origin::Template(spec) = &source.origin else {
            return Err(error("make requires a defining word"));
        };
        let span = argument.span.clone();
        self.charge(source.instructions.len(), &span)?;
        let bound = super::quotation::bind(spec, argument, names, words, captures, self)?;
        let mut word = source.clone();
        word.name = name.value;
        word.path = names.scopes.path(&name);
        word.origin = Origin::Generated {
            template: source.name,
            definition: spec.site.clone(),
            invocation: name.span,
            argument: span.clone(),
            values: bound.values,
        };
        for inst in &mut word.instructions {
            match inst.op {
                Op::Parameter(id) => {
                    inst.op = bound.ops[id];
                    inst.span = span.clone();
                }
                Op::Splice(id) => inst.op = bound.ops[id],
                _ => {}
            }
        }
        Ok((word, bound.helpers))
    }

    pub(super) fn charge(&mut self, size: usize, span: &Span) -> Result<(), Diagnostic> {
        self.entries += 1;
        if self.entries > 256 {
            return Err(Diagnostic::new(
                span.clone(),
                "dictionary exceeds 256 generated words",
            ));
        }
        self.charge_instructions(size, span)
    }

    pub(super) fn charge_instructions(
        &mut self,
        size: usize,
        span: &Span,
    ) -> Result<(), Diagnostic> {
        self.instructions += size;
        if self.instructions > 16384 {
            return Err(Diagnostic::new(
                span.clone(),
                "generated code exceeds 16384 instructions",
            ));
        }
        Ok(())
    }
}
