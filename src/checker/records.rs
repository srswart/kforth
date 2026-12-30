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
                ("find", Self::Find),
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

    pub(crate) fn available(self, item: Type) -> bool {
        (!self.needs_copy() || item.is_copy())
            && (self != Self::Find || self.output(item).is_some())
    }

    fn needs_copy(self) -> bool {
        matches!(self, Self::At | Self::Get | Self::Find)
    }

    pub(crate) fn inputs(self, owner: Type, item: Type) -> Vec<Type> {
        let seq = owner.resource().unwrap();
        let shared = Type::Shared(seq);
        let exclusive = Type::Exclusive(seq);
        match self {
            Self::Push => vec![exclusive, item],
            Self::Pop => vec![exclusive],
            Self::At | Self::KeyAt => vec![shared, Type::I32],
            Self::Find | Self::Get | Self::Has => vec![shared, Type::String],
            Self::Put => vec![exclusive, Type::String, item],
            Self::Remove => vec![exclusive, Type::String],
            Self::Capacity => vec![shared],
        }
    }

    pub(crate) fn output(self, item: Type) -> Option<Type> {
        match self {
            Self::Push | Self::Put => None,
            Self::Pop | Self::At | Self::Get | Self::Remove => Some(item),
            Self::Find => item.with_options(1),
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
    bindings: &[Option<Type>; 3],
) -> Result<Option<Op<'a>>, Diagnostic> {
    let Some((prefix, field)) = name.split_once('.') else {
        return Ok(None);
    };
    if prefix.starts_with('?') {
        return option_constructor(prefix, field, names, words, bindings, span).map(Some);
    }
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
        return Ok(Some(Op::Variant {
            owner: VariantOwner::Named(record),
            tag,
        }));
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
        if method == SequenceOp::Find && item.with_options(1).is_none() {
            return Err(Diagnostic::new(
                span.clone(),
                "map value exceeds option layout limit",
            ));
        }
        if method.needs_copy() && !item.is_copy() {
            return Err(Diagnostic::new(
                span.clone(),
                if method == SequenceOp::Find {
                    "find requires a copyable value, use remove to move it out"
                } else if owner.ty.is_map() {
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
    pub(crate) fn mentions_type(&self, ty: Type) -> bool {
        self.has_variant_payload(ty)
            || (self.emitted()
                && self
                    .inputs
                    .iter()
                    .chain(&self.output)
                    .chain(self.instructions.iter().flat_map(|i| &i.outputs))
                    .any(|v| v.ty.base_type() == ty))
    }

    fn has_variant_payload(&self, ty: Type) -> bool {
        matches!(&self.origin, Origin::Enum(variants) if variants.iter().any(|v| v.payload.is_some_and(|p| p.base_type() == ty)))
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
            let variant = if let Some(tag) = option_tag(site.value) {
                let Some(Type::Optional(ty)) = state.stack.last().map(|v| v.ty) else {
                    return Err(Diagnostic::new(
                        site.span.clone(),
                        "WHEN Some or None requires an option",
                    ));
                };
                Some(Op::Variant {
                    owner: VariantOwner::Optional(ty),
                    tag,
                })
            } else {
                projection(
                    site.value,
                    self.names,
                    self.earlier,
                    &site.span,
                    self.budget.as_deref().map_or(&[None; 3], |b| &b.bindings),
                )?
            };
            let Some(Op::Variant { owner, tag }) = variant else {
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
        let owner = enumeration.unwrap();
        let missing = match owner {
            VariantOwner::Optional(_) => ["None", "Some"]
                .into_iter()
                .enumerate()
                .find(|(i, _)| !seen.contains(i))
                .map(|(_, v)| v),
            VariantOwner::Named(id) => {
                let Origin::Enum(variants) = &self.earlier[id].origin else {
                    unreachable!()
                };
                variants
                    .iter()
                    .enumerate()
                    .find(|(i, _)| !seen.contains(i))
                    .map(|(_, v)| v.name)
            }
        };
        if let Some(name) = missing {
            return Err(Diagnostic::new(
                end.clone(),
                format!("missing WHEN for {name}"),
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

impl VariantOwner {
    pub(crate) fn ty(self, words: &[Word<'_>]) -> Type {
        match self {
            Self::Named(id) => words[id].output.unwrap().ty,
            Self::Optional(opt) => Type::Optional(opt),
        }
    }
    pub(crate) fn payload(self, words: &[Word<'_>], tag: usize) -> Option<Type> {
        match self {
            Self::Named(id) => words[id].variant(tag).payload,
            Self::Optional(opt) => (tag == 1).then(|| opt.payload()),
        }
    }
}

pub(super) fn option_tag(label: &str) -> Option<usize> {
    if label.eq_ignore_ascii_case("some") {
        Some(1)
    } else if label.eq_ignore_ascii_case("none") {
        Some(0)
    } else {
        None
    }
}

fn option_constructor<'a>(
    prefix: &str,
    variant: &str,
    names: &Names,
    words: &[Word<'_>],
    bindings: &[Option<Type>; 3],
    span: &Span,
) -> Result<Op<'a>, Diagnostic> {
    let tag = option_tag(variant)
        .ok_or_else(|| Diagnostic::new(span.clone(), "expected Some or None"))?;
    let base = prefix.trim_start_matches('?');
    let depth = prefix.len() - base.len();
    let ty = if let Some(ty) = Type::builtin_type(base) {
        ty
    } else if let Some(i) = Type::parameter_index(base)
        && let Some(ty) = bindings[i as usize]
    {
        ty
    } else {
        names
            .get(base, span)?
            .and_then(|id| words.get(id))
            .filter(|w| {
                matches!(
                    w.origin,
                    Origin::Record(_) | Origin::Enum(_) | Origin::Sequence(_)
                )
            })
            .and_then(|w| w.output)
            .map(|v| v.ty)
            .ok_or_else(|| {
                Diagnostic::new(span.clone(), "unknown or unbound option payload type")
            })?
    };
    let Some(Type::Optional(opt)) = ty.with_options(depth) else {
        return Err(Diagnostic::new(
            span.clone(),
            "unsupported option payload or layout exceeds 64 values",
        ));
    };
    Ok(Op::Variant {
        owner: VariantOwner::Optional(opt),
        tag,
    })
}
