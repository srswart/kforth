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
        let method = match field.to_ascii_lowercase().as_str() {
            "push" => SequenceOp::Push,
            "pop" => SequenceOp::Pop,
            "capacity" => SequenceOp::Capacity,
            "at" if item.is_copy() => SequenceOp::At,
            "at" => {
                return Err(Diagnostic::new(
                    span.clone(),
                    "indexed reads require a copyable element, use pop to move it out",
                ));
            }
            _ => {
                return Err(Diagnostic::new(
                    span.clone(),
                    format!("unknown sequence operation {field}"),
                ));
            }
        };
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
