//! A record declaration occupies one dictionary slot. Projections resolve
//! against its field list without synthesizing names or shifting word IDs.
use super::*;

pub(super) fn constructor<'a>(def: Definition<'a>, names: &super::Names) -> Word<'a> {
    let (origin, op) = match def.form {
        Form::Enum(variants) => (Origin::Enum(variants), None),
        Form::Record(fields) => (Origin::Record(fields), Some(Op::Pack)),
        Form::Sequence(item) => (Origin::Sequence(item), Some(Op::NewSequence)),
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
    let instructions = op
        .into_iter()
        .map(|op| Instruction {
            op,
            inputs: inputs.clone(),
            outputs: vec![output],
            span: def.name.span.clone(),
            prefix_len: 0,
        })
        .collect();
    Word {
        origin,
        name: def.name.value,
        path: names.scopes.path(&def.name),
        inputs,
        output: Some(output),
        instructions,
        needs_depth: false,
        exported: false,
        declaration: None,
    }
}

impl SequenceOp {
    pub(crate) fn methods(owner: Type) -> &'static [(&'static str, Self)] {
        if owner.is_map() {
            return &[
                ("put", Self::Put),
                ("has?", Self::Has),
                ("get", Self::Get),
                ("remove", Self::Remove),
                ("key-at", Self::KeyAt),
                ("capacity", Self::Capacity),
            ];
        }
        &[
            ("push", Self::Push),
            ("pop", Self::Pop),
            ("capacity", Self::Capacity),
            ("at", Self::At),
        ]
    }

    pub(crate) fn needs_copy(self) -> bool {
        matches!(self, Self::At | Self::Get)
    }

    pub(crate) fn inputs(self, owner: Type, item: Type) -> Vec<Type> {
        let seq = owner.resource().unwrap();
        let shared = Type::Shared(seq);
        let exclusive = Type::Exclusive(seq);
        match self {
            Self::Push => vec![exclusive, item],
            Self::Pop => vec![exclusive],
            Self::At | Self::KeyAt => vec![shared, Type::I32],
            Self::Get | Self::Has => vec![shared, Type::String],
            Self::Put => vec![exclusive, Type::String, item],
            Self::Remove => vec![exclusive, Type::String],
            Self::Capacity => vec![shared],
        }
    }

    pub(crate) fn output(self, item: Type) -> Option<Type> {
        match self {
            Self::Push | Self::Put => None,
            Self::Pop | Self::At | Self::Get | Self::Remove => Some(item),
            Self::KeyAt => Some(Type::String),
            Self::Capacity | Self::Has => Some(Type::I32),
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
        origin: Origin::Enum(variants),
        ..
    }) = words.get(record)
    {
        let tag = variants
            .iter()
            .position(|v| v.name.eq_ignore_ascii_case(field))
            .ok_or_else(|| {
                Diagnostic::new(span.clone(), format!("unknown variant {field} of {prefix}"))
            })?;
        return Ok(Some(Op::Variant { owner: record, tag }));
    }
    if let Some(Word {
        origin: Origin::Sequence(item),
        output: Some(owner),
        ..
    }) = words.get(record)
    {
        let kind = if owner.ty.is_map() { "map" } else { "sequence" };
        let &(_, method) = SequenceOp::methods(owner.ty)
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(field))
            .ok_or_else(|| {
                Diagnostic::new(span.clone(), format!("unknown {kind} operation {field}"))
            })?;
        if method.needs_copy() && !item.is_copy() {
            return Err(Diagnostic::new(
                span.clone(),
                if owner.ty.is_map() {
                    "get requires a copyable value, use remove to move it out"
                } else {
                    "indexed reads require a copyable element, use pop to move it out"
                },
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

impl<'a> Word<'a> {
    pub(crate) fn has_variant_payload(&self, ty: Type) -> bool {
        matches!(&self.origin, Origin::Enum(variants) if variants.iter().any(|v| v.payload == Some(ty)))
    }

    pub(crate) fn variant(&self, tag: usize) -> &crate::syntax::Variant<'a> {
        let Origin::Enum(variants) = &self.origin else {
            unreachable!("checked enum")
        };
        &variants[tag]
    }
}

impl<'a> Body<'a, '_> {
    pub(super) fn match_arms(
        &mut self,
        arms: &[crate::syntax::MatchArm<'a>],
        end: &Span,
        state: &mut State,
    ) -> Result<(), Diagnostic> {
        let mut seen = std::collections::HashSet::new();
        let mut checked = Vec::new();
        let mut enumeration = None;
        for arm in arms {
            let site = &arm.variant;
            let Some(Op::Variant { owner, tag }) =
                projection(site.value, self.names, self.earlier, &site.span)?
            else {
                return Err(Diagnostic::new(
                    site.span.clone(),
                    "WHEN requires a qualified enum variant",
                ));
            };
            if enumeration.replace(owner).is_some_and(|id| id != owner) {
                return Err(Diagnostic::new(
                    site.span.clone(),
                    "WHEN arms must belong to one enum",
                ));
            }
            if !seen.insert(tag) {
                return Err(Diagnostic::new(site.span.clone(), "duplicate WHEN variant"));
            }
            checked.push((owner, tag, arm));
        }
        let Origin::Enum(variants) = &self.earlier[enumeration.unwrap()].origin else {
            unreachable!()
        };
        if let Some((_, missing)) = variants.iter().enumerate().find(|(i, _)| !seen.contains(i)) {
            return Err(Diagnostic::new(
                end.clone(),
                format!("missing WHEN for {}", missing.name),
            ));
        }
        // The last arm needs no tag comparison once every variant is accounted for.
        let mut exits = Vec::new();
        for (index, (owner, tag, arm)) in checked.into_iter().enumerate() {
            let span = &arm.variant.span;
            let unpack = Op::VariantPayload { owner, tag };
            if index + 1 == arms.len() {
                self.apply(unpack, span, state)?;
                self.nested(span, &arm.body, state)?;
            } else {
                self.apply(Op::VariantTag { owner, tag }, span, state)?;
                let head = self.branch_start(span, state)?;
                let mut taken = state.clone();
                self.apply(unpack, span, &mut taken)?;
                self.nested(span, &arm.body, &mut taken)?;
                let split = self.branch_else(head, span, &taken);
                exits.push((split, taken));
            }
        }
        for (split, taken) in exits.into_iter().rev() {
            self.branch_join(split, taken, state, end, "MATCH arms")?;
        }
        Ok(())
    }
}
