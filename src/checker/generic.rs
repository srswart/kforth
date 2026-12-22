//! Bind signature variables from the input suffix. A concrete call is checked
//! as a private word, so its stack frame and loans obey the ordinary rules.
use super::*;
use dictionary::Budget;

pub(super) fn declare<'a>(
    def: Definition<'a>,
    names: &super::Names,
    words: &[Word<'a>],
) -> Result<Word<'a>, Diagnostic> {
    let inputs: Vec<_> = def
        .inputs
        .iter()
        .enumerate()
        .map(|(id, p)| Value { id, ty: p.value })
        .collect();
    if !inputs.iter().any(|v| v.ty.parameter().is_some()) {
        return Err(Diagnostic::new(
            def.name.span,
            "a generic word needs an input type parameter T, U or V",
        ));
    }
    if let Some(result) = &def.output
        && let Some(i) = result.value.parameter()
        && !inputs.iter().any(|v| v.ty.parameter() == Some(i))
    {
        return Err(Diagnostic::new(
            result.span.clone(),
            "unbound generic result type",
        ));
    }
    // Deferred type checking must never grant access to later declarations.
    let mut parameters = [None; 3];
    for i in inputs.iter().filter_map(|v| v.ty.parameter()) {
        parameters[i as usize] = Some(Type::Parameter(i));
    }
    let mut pending = vec![def.body.as_slice()];
    while let Some(body) = pending.pop() {
        for t in body {
            match &t.value {
                Token::Match { arms, .. } => {
                    for arm in arms {
                        if records::option_tag(arm.variant.value).is_some() {
                            pending.push(&arm.body);
                            continue;
                        }
                        if !matches!(
                            records::projection(
                                arm.variant.value,
                                names,
                                words,
                                &arm.variant.span,
                                &parameters
                            )?,
                            Some(Op::Variant { .. })
                        ) {
                            return Err(Diagnostic::new(
                                arm.variant.span.clone(),
                                "unknown enum variant",
                            ));
                        }
                        pending.push(&arm.body);
                    }
                }
                Token::If(b) => {
                    pending.push(&b.when_true);
                    pending.push(&b.when_false);
                }
                Token::Loop(b) => {
                    pending.push(&b.test);
                    if let Some(arm) = &b.while_body {
                        pending.push(&arm.value);
                    }
                }
                _ => {
                    if matches!(
                        resolve(t, names, words, None, &parameters)?,
                        Op::Parameter(_) | Op::Splice(_)
                    ) {
                        return Err(Diagnostic::new(
                            t.span.clone(),
                            "param or splice requires a defining word",
                        ));
                    }
                }
            }
        }
    }
    let output = def.output.as_ref().map(|t| Value {
        id: inputs.len(),
        ty: t.value,
    });
    Ok(Word {
        name: def.name.value,
        path: names.scopes.path(&def.name),
        inputs,
        output,
        origin: Origin::Generic(Box::new(def)),
        instructions: vec![],
        needs_depth: false,
        exported: false,
        declaration: None,
    })
}

impl<'a> Budget<'a> {
    pub(super) fn specialize(
        &mut self,
        def: &Definition<'a>,
        args: &[Value],
        site: &Span,
        names: &super::Names,
        words: &[Word<'a>],
    ) -> Result<usize, Diagnostic> {
        let mut bound = [None; 3];
        for (&arg, p) in args.iter().zip(&def.inputs) {
            if let Some(i) = p.value.parameter() {
                let mut payload = arg.ty;
                for _ in 0..p.value.option_depth() {
                    let Type::Optional(opt) = payload else {
                        return Err(Diagnostic::new(
                            site.clone(),
                            format!("expected {}, found {}", p.value, arg.ty),
                        ));
                    };
                    payload = opt.payload();
                }
                match payload {
                    Type::I32
                    | Type::String
                    | Type::Image
                    | Type::Buffer
                    | Type::Record(_)
                    | Type::Sequence(_)
                    | Type::Optional(_) => {}
                    Type::Shared(_) | Type::Exclusive(_) => {
                        return Err(Diagnostic::new(
                            site.clone(),
                            "a reference cannot bind a type parameter",
                        ));
                    }
                    _ => {
                        return Err(Diagnostic::new(
                            site.clone(),
                            "generic calls require a type allowed in a word signature",
                        ));
                    }
                }
                let ty = bound[i as usize].get_or_insert(payload);
                require_type(Value { ty: payload, ..arg }, *ty, site)?;
            }
        }
        // IDs in the pending list start after all source words and quotations.
        // The prompt may also reuse a helper already linked from a definition.
        let path = names.scopes.path(&def.name);
        let same = |w: &Word<'_>| {
            matches!(w.origin, Origin::Instance)
                && w.path == path
                && w.inputs.iter().map(|a| a.ty).eq(args.iter().map(|a| a.ty))
        };
        if let Some(i) = self.instances.iter().position(same) {
            return Ok(self.base + i);
        }
        if words.len() == self.base
            && let Some(i) = words.iter().position(same)
        {
            return Ok(i);
        }
        self.charge(0, site)?;
        let mut concrete = def.clone();
        concrete.form = Form::Plain;
        for p in concrete.inputs.iter_mut().chain(&mut concrete.output) {
            if let Some(i) = p.value.parameter() {
                p.value = bound[i as usize]
                    .unwrap()
                    .with_options(p.value.option_depth())
                    .ok_or_else(|| {
                        Diagnostic::new(
                            site.clone(),
                            "unsupported option payload or layout exceeds 64 values",
                        )
                    })?;
            }
        }
        self.enter(site)?;
        let outer = std::mem::replace(&mut self.bindings, bound);
        let checked = check_word(concrete, names, words, self);
        self.bindings = outer;
        self.leave();
        let mut instance = checked.map_err(|mut e| {
            e.expansion_span = Some(site.clone());
            e.message = format!("in generic `{}`: {}", def.name.value, e.message);
            e
        })?;
        self.charge_instructions(instance.instructions.len(), site)?;
        instance.origin = Origin::Instance;
        let id = self.base + self.instances.len();
        self.instances.push(instance);
        Ok(id)
    }
}
