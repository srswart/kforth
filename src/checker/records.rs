//! A record declaration occupies one dictionary slot. Projections resolve
//! against its field list without synthesizing names or shifting word IDs.
use super::*;

pub(super) fn constructor<'a>(def: Definition<'a>, names: &super::Names) -> Word<'a> {
    let (origin, op) = match def.form {
        Form::Record(fields) => (Origin::Record(fields), Op::Pack),
        Form::Sequence(item) => (Origin::Sequence(item), Op::NewSequence),
        _ => unreachable!(),
    };
    let inputs: Vec<_> = def
        .inputs
        .iter()
        .enumerate()
        .map(|(id, t)| Value { id, ty: t.value })
        .collect();
    let output = Value {
        id: inputs.len(),
        ty: def.output.unwrap().value,
    };
    let instruction = Instruction {
        op,
        inputs: inputs.clone(),
        outputs: vec![output],
        span: def.name.span.clone(),
        prefix_len: 0,
    };
    Word {
        origin,
        name: def.name.value,
        path: names.scopes.path(&def.name),
        inputs,
        output: Some(output),
        instructions: vec![instruction],
        needs_depth: false,
        exported: false,
        declaration: None,
    }
}

impl SequenceOp {
    pub(crate) fn methods() -> &'static [(&'static str, Self)] {
        &[
            ("push", Self::Push),
            ("pop", Self::Pop),
            ("capacity", Self::Capacity),
            ("at", Self::At),
        ]
    }

    pub(crate) fn needs_copy(self) -> bool {
        self == Self::At
    }

    pub(crate) fn inputs(self, owner: Type, item: Type) -> Vec<Type> {
        let seq = owner.resource().unwrap();
        let shared = Type::Shared(seq);
        let exclusive = Type::Exclusive(seq);
        match self {
            Self::Push => vec![exclusive, item],
            Self::Pop => vec![exclusive],
            Self::At => vec![shared, Type::I32],
            Self::Capacity => vec![shared],
        }
    }

    pub(crate) fn output(self, item: Type) -> Option<Type> {
        match self {
            Self::Push => None,
            Self::Pop | Self::At => Some(item),
            Self::Capacity => Some(Type::I32),
        }
    }
}

pub(super) fn projection<'a>(
    name: &str,
    names: &super::Names,
    words: &[Word<'_>],
    span: &Span,
) -> Result<Option<Op<'a>>, Diagnostic> {
    let Some((prefix, field)) = name.split_once('.') else {
        return Ok(None);
    };
    let Some(record) = names.get(prefix, span)? else {
        return Ok(None);
    };
    if let Some(Word {
        origin: Origin::Sequence(item),
        ..
    }) = words.get(record)
    {
        let &(_, method) = SequenceOp::methods()
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(field))
            .ok_or_else(|| {
                Diagnostic::new(span.clone(), format!("unknown sequence operation {field}"))
            })?;
        if method.needs_copy() && !item.is_copy() {
            return Err(Diagnostic::new(
                span.clone(),
                "indexed reads require a copyable element, use pop to move it out",
            ));
        }
        return Ok(Some(Op::Sequence {
            constructor: record,
            method,
        }));
    }
    let Some(Word {
        origin: Origin::Record(fields),
        ..
    }) = words.get(record)
    else {
        return Ok(None);
    };
    let field = if field == "*" {
        None
    } else {
        Some(
            fields
                .iter()
                .position(|f| f.eq_ignore_ascii_case(field))
                .ok_or_else(|| {
                    Diagnostic::new(span.clone(), format!("unknown field `{field}` of {prefix}"))
                })?,
        )
    };
    Ok(Some(Op::Field { record, field }))
}

pub(super) fn check_field(
    word: &Word<'_>,
    arg: Value,
    field: Option<usize>,
    span: &Span,
) -> Result<(), Diagnostic> {
    let expected = word.output.unwrap().ty;
    if let Type::Shared(Resource::Record(r)) = arg.ty {
        require_type(
            Value {
                ty: Type::Record(r),
                ..arg
            },
            expected,
            span,
        )?;
        if !field.is_some_and(|i| word.inputs[i].ty.is_copy()) {
            return Err(Diagnostic::new(
                span.clone(),
                "a shared borrow can read only one copyable field",
            ));
        }
        Ok(())
    } else {
        require_type(arg, expected, span)
    }
}
