//! Execute the same checked value IDs that the Rust backend lowers to locals.
pub mod assertions;
mod channel;
pub mod debug;
pub(crate) mod division;
mod laws;
pub(crate) mod output;
#[cfg(target_arch = "wasm32")]
pub mod remote;
pub(crate) mod storage;
pub(crate) mod tasks;
mod worker;
use crate::bindings::ui::{Control, View};
use crate::syntax::{Declaration, Element};
pub(crate) use storage::Store;

use crate::{
    bindings::{Image, ImageOp, Operation, Work},
    checker::{
        Binary, Comparison, Division, Instruction, Op, Submission, Unary, Value as Slot, Word,
    },
    syntax::Type,
};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Int(i32),
    Handle(Element),
    Task(usize),
    Port(usize),
    Map(
        crate::syntax::SequenceType,
        storage::Sequence<(Rc<String>, Value)>,
    ),
    Sequence(crate::syntax::SequenceType, storage::Sequence<Value>),
    Optional(crate::syntax::OptionType, Option<Rc<Value>>),
    Record(crate::syntax::RecordType, Rc<Vec<Value>>),
    Token {
        target: usize,
        effect: usize,
    },
    Cell(usize),
    BufferCell(usize),
    Text(Rc<str>),
    Owned(Rc<String>),
    Image(Rc<Image>),
    Buffer(storage::Buffer),
    // Local slot in the current frame. The checker forbids escape into a call or result.
    Reference(usize),
}

impl Value {
    fn integer(&self) -> i32 {
        let Self::Int(n) = self else { unreachable!() };
        *n
    }

    pub fn ty(&self) -> Type {
        match self {
            Self::Handle(element) => Type::Element(*element),
            Self::Int(_) => Type::I32,
            Self::Map(ty, _) | Self::Sequence(ty, _) => Type::Sequence(*ty),
            Self::Optional(ty, _) => Type::Optional(*ty),
            Self::Record(ty, _) => Type::Record(*ty),
            Self::Token { effect, .. } => Type::Xt(*effect),
            Self::Cell(_) => Type::Cell,
            Self::BufferCell(_) => Type::BufferCell,
            Self::Text(_) => Type::Str,
            Self::Owned(_) => Type::String,
            Self::Image(_) => Type::Image,
            Self::Buffer(_) => Type::Buffer,
            Self::Port(_) | Self::Task(_) | Self::Reference(_) => {
                unreachable!("references are local")
            }
        }
    }

    pub fn text_bytes(&self) -> usize {
        match self {
            Self::Text(s) => s.len(),
            Self::Owned(s) => s.len(),
            Self::Map(_, map) => map
                .items
                .iter()
                .map(|(key, value)| key.len() + value.text_bytes())
                .sum(),
            Self::Sequence(_, seq) => seq.items.iter().map(Value::text_bytes).sum(),
            Self::Optional(_, v) => v.as_deref().map_or(0, Value::text_bytes),
            Self::Record(_, fields) => fields.iter().map(Value::text_bytes).sum(),
            _ => 0,
        }
    }
}

// Retention limits apply to the leaves even when the outer stack has one item.
pub(crate) fn leaves(stack: &[Value]) -> impl Iterator<Item = &Value> {
    let mut pending: Vec<_> = stack.iter().rev().collect();
    std::iter::from_fn(move || {
        loop {
            match pending.pop()? {
                Value::Map(_, map) => pending.extend(map.items.iter().rev().map(|(_, v)| v)),
                Value::Sequence(_, seq) => pending.extend(seq.items.iter().rev()),
                Value::Optional(_, v) => pending.extend(v.as_deref()),
                Value::Record(_, fields) => pending.extend(fields.iter().rev()),
                other => return Some(other),
            }
        }
    })
}

pub(crate) use tasks::TEXT_WORK_LIMIT;
pub(crate) const IMAGE_WORK_LIMIT: usize = 16 * 1024 * 1024;

pub(crate) fn evaluate(
    program: &Submission<'_>,
    stack: &[Value],
    storage: &mut Store,
    view: &mut View,
    trace: Option<debug::Trace<'_>>,
    failure: &mut Option<crate::Diagnostic>,
) -> Result<(Vec<Value>, String), &'static str> {
    #[cfg(target_arch = "wasm32")]
    remote::dictionary(program.dictionary);
    execute_frame(
        Expression {
            words: program.module.linked_words(),
            instructions: &program.instructions,
            outputs: &program.outputs,
        },
        stack,
        storage,
        view,
        trace,
        failure,
    )
}

struct Expression<'s, 'a> {
    words: &'s [Word<'a>],
    instructions: &'s [Instruction<'a>],
    outputs: &'s [Slot],
}

fn execute_frame(
    expression: Expression<'_, '_>,
    stack: &[Value],
    storage: &mut Store,
    view: &mut View,
    mut trace: Option<debug::Trace<'_>>,
    failure: &mut Option<crate::Diagnostic>,
) -> Result<(Vec<Value>, String), &'static str> {
    tasks::begin();
    storage.begin();
    view.begin();
    // Existing declarations keep their values across dictionary rechecks.
    let prior = storage.cells.len();
    storage.cells.extend(
        expression
            .words
            .iter()
            .filter_map(|w| match w.declaration {
                Some(Declaration::Variable(n)) => Some(n),
                _ => None,
            })
            .skip(prior),
    );
    storage.initialize(expression.words.iter().filter_map(|w| match w.declaration {
        Some(Declaration::Buffer(n)) => Some(n),
        _ => None,
    }))?;
    std::thread::scope(|scope| {
        let mut machine = Machine {
            view,
            scope: Some(scope),
            jobs: Vec::new(),
            channels: Vec::new(),
            storage,
            output: output::Output::default(),
            words: expression.words,
            failure: None,
            stage_site: None,
            steps: 100_000,
            image_work: IMAGE_WORK_LIMIT,
            bytes: TEXT_WORK_LIMIT,
        };
        let mut frame = stack.iter().cloned().map(Some).collect();
        if let Err(e) = machine.run(expression.instructions, &mut frame, 0, 0, trace.as_mut()) {
            *failure = machine.failure.take();
            return Err(e);
        }
        let stack = expression
            .outputs
            .iter()
            .map(|v| frame[v.id].take().unwrap())
            .collect();
        Ok((stack, machine.output.into_text()))
    })
}

/// The checker has validated every reachable operation, including quotations.
pub(crate) fn staged_integers(
    code: &[Instruction<'_>],
    words: &[Word<'_>],
    results: &[Slot],
    remaining: &mut usize,
) -> Result<Vec<i32>, crate::Diagnostic> {
    let mut machine = Machine {
        jobs: Vec::new(),
        channels: Vec::new(),
        view: &mut View::default(),
        scope: None,
        storage: &mut Store::default(),
        output: output::Output::default(),
        words,
        steps: *remaining,
        failure: None,
        stage_site: Some(0..0),
        bytes: 0,
        image_work: 0,
    };
    let mut frame = Vec::new();
    machine
        .run(code, &mut frame, 0, 0, None)
        .map_err(|reason| {
            crate::Diagnostic::new(
                machine.stage_site.take().unwrap(),
                format!("compile-time {reason}"),
            )
        })?;
    *remaining = machine.steps;
    Ok(results
        .iter()
        .map(|v| frame[v.id].as_ref().unwrap().integer())
        .collect())
}

type Frame = Vec<Option<Value>>;

// IDs increase in source order. Untaken arms can leave gaps before any result,
// including the first copy in a shuffle or the remainder of /mod.
fn store(slots: &mut Frame, id: usize, value: Value) {
    debug_assert!(id >= slots.len());
    slots.resize_with(id, || None);
    slots.push(Some(value));
}

fn transfer(slots: &mut Frame, inputs: &[Slot], outputs: &[Slot]) {
    debug_assert_eq!(inputs.len(), outputs.len());
    for (from, to) in inputs.iter().zip(outputs) {
        let value = slots[from.id].take().unwrap();
        store(slots, to.id, value);
    }
}

struct Machine<'a, 's, 'env: 's> {
    scope: Option<&'s std::thread::Scope<'s, 'env>>,
    jobs: Vec<Option<tasks::Job<'s, worker::Payload>>>,
    channels: Vec<channel::Port<'s, worker::Payload>>,
    storage: &'a mut Store,
    view: &'a mut View,
    output: output::Output,
    words: &'env [Word<'env>],
    failure: Option<crate::Diagnostic>,
    stage_site: Option<crate::Span>,
    steps: usize,
    image_work: usize,
    bytes: usize,
}

impl Machine<'_, '_, '_> {
    fn charge(&mut self, bytes: usize) -> Result<(), &'static str> {
        tasks::text(bytes)?;
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or("text budget exceeded")?;
        Ok(())
    }

    fn map_op(
        &mut self,
        slots: &mut Frame,
        owner: usize,
        inst: &Instruction<'_>,
    ) -> Result<Option<Value>, &'static str> {
        use crate::checker::SequenceOp;
        use Value::*;
        let mut operands = inst.inputs[1..].iter().map(|v| slots[v.id].take().unwrap());
        let key = operands.next();
        let value = operands.next();
        let Some(Map(_, map)) = &mut slots[owner] else {
            unreachable!()
        };
        let Op::Sequence { method, .. } = inst.op else {
            return Ok(Some(Int(map.items.len() as i32)));
        };
        Ok(Some(match (method, key) {
            (SequenceOp::Capacity, _) => Int(map.capacity as i32),
            (SequenceOp::KeyAt, Some(Int(i))) => {
                let key = &map.at(self.storage, i)?.0;
                self.charge(key.len())?;
                Owned(Rc::new(key.as_ref().clone()))
            }
            (SequenceOp::Has, Some(Owned(key))) => {
                Int(-i32::from(map.find(self.storage, &key)?.is_some()))
            }
            (SequenceOp::Find, Some(Owned(key))) => {
                let Type::Optional(ty) = inst.outputs[0].ty else {
                    unreachable!()
                };
                Optional(ty, map.lookup(self.storage, &key)?.cloned().map(Rc::new))
            }
            (SequenceOp::Get, Some(Owned(key))) => map.get(self.storage, &key)?.clone(),
            (SequenceOp::Remove, Some(Owned(key))) => map.remove(self.storage, &key)?,
            (SequenceOp::Put, Some(Owned(key))) => {
                map.put(self.storage, key, value.unwrap())?;
                return Ok(None);
            }
            _ => unreachable!("checked map method"),
        }))
    }

    fn charge_image(&mut self, bytes: usize) -> Result<(), &'static str> {
        self.image_work = self
            .image_work
            .checked_sub(bytes)
            .ok_or("image work budget exceeded")?;
        Ok(())
    }

    fn image_op(
        &mut self,
        op: ImageOp,
        work: Work,
        inst: &Instruction<'_>,
        slots: &mut Frame,
    ) -> Result<Option<Value>, &'static str> {
        if work == Work::SamplePixels {
            self.charge_image(Image::SAMPLE_SIZE * Image::SAMPLE_SIZE * 4)?;
            return Ok(Some(Value::Image(Rc::new(Image::sample()))));
        }
        let first = inst.inputs[0].id;
        let owner = match slots[first] {
            Some(Value::Reference(i)) => i,
            _ => first,
        };
        if work == Work::ImagePixels {
            let Some(Value::Image(img)) = &mut slots[owner] else {
                unreachable!()
            };
            let bytes = img.pixels().len();
            self.charge_image(bytes)?;
            if Rc::strong_count(img) > 1 {
                self.charge_image(bytes)?;
            }
            if op == ImageOp::Invert {
                Rc::make_mut(img).invert();
                return Ok(None);
            }
            Rc::make_mut(img).grayscale();
            return Ok(slots[owner].take());
        }
        let Some(Value::Image(img)) = &slots[owner] else {
            unreachable!()
        };
        let coord = |n: usize| slots[inst.inputs[n].id].as_ref().unwrap().integer();
        Ok(Some(Value::Int(match op {
            ImageOp::Width => img.width(),
            ImageOp::Height => img.height(),
            ImageOp::Red => img.red(coord(1), coord(2))?,
            ImageOp::Sample | ImageOp::Grayscale | ImageOp::Invert => unreachable!(),
        })))
    }

    fn run(
        &mut self,
        code: &[Instruction<'_>],
        slots: &mut Frame,
        depth: usize,
        base: usize,
        mut trace: Option<&mut debug::Trace<'_>>,
    ) -> Result<(), &'static str> {
        use Value::*;
        if depth > 64 {
            return Err("call depth exceeded");
        }
        // One scratch vector per call frame, shared by all its loop back edges.
        let mut carried = Vec::new();
        let mut pc = 0;
        while let Some(inst) = code.get(pc) {
            if let Some(debug) = trace.as_deref_mut() {
                debug.before(self, slots, pc, inst)?;
            }
            pc += 1;
            if let Some(site) = &mut self.stage_site {
                *site = inst.span.clone();
            } else {
                tasks::tick()?;
            }
            self.steps = self
                .steps
                .checked_sub(1)
                .ok_or("instruction budget exceeded")?;
            let id = |n: usize| inst.inputs[n].id;
            let get = |n| slots[id(n)].as_ref().unwrap();
            let value = match inst.op {
                Op::Ui(Control::Get(element)) => {
                    self.view.require(element)?;
                    Handle(element)
                }
                Op::Ui(Control::Text) => {
                    let Handle(element) = *get(1) else {
                        unreachable!()
                    };
                    match get(0) {
                        Int(n) => self.view.text(element, &n.to_string())?,
                        Text(s) => self.view.text(element, s)?,
                        Owned(s) => self.view.text(element, s)?,
                        _ => unreachable!("checked text"),
                    }
                    continue;
                }
                Op::Ui(Control::Marker) => {
                    self.view.mark(get(0).integer(), get(1).integer())?;
                    continue;
                }
                Op::Ui(Control::Listen(event)) => {
                    let Token { target, .. } = *get(1) else {
                        unreachable!()
                    };
                    self.view.listen(event, target)?;
                    continue;
                }
                Op::Variant {
                    owner: crate::checker::VariantOwner::Optional(ty),
                    ..
                } => Optional(
                    ty,
                    inst.inputs
                        .first()
                        .map(|v| Rc::new(slots[v.id].take().unwrap())),
                ),
                Op::VariantTag {
                    owner: crate::checker::VariantOwner::Optional(_),
                    tag,
                } => {
                    let Optional(_, v) = get(0) else {
                        unreachable!()
                    };
                    Int(-i32::from(usize::from(v.is_some()) == tag))
                }
                Op::VariantPayload {
                    owner: crate::checker::VariantOwner::Optional(_),
                    tag,
                } => {
                    let Some(Optional(_, v)) = slots[id(0)].take() else {
                        unreachable!()
                    };
                    debug_assert_eq!(usize::from(v.is_some()), tag);
                    let Some(v) = v else {
                        continue;
                    };
                    Rc::unwrap_or_clone(v)
                }
                Op::Variant { tag, .. } => {
                    let Type::Record(ty) = inst.outputs[0].ty else {
                        unreachable!()
                    };
                    let mut fields = vec![Int(tag as i32)];
                    fields.extend(inst.inputs.iter().map(|v| slots[v.id].take().unwrap()));
                    Record(ty, Rc::new(fields))
                }
                Op::VariantTag { tag, .. } => {
                    let Record(_, fields) = get(0) else {
                        unreachable!()
                    };
                    Int(-i32::from(fields[0].integer() == tag as i32))
                }
                Op::VariantPayload { tag, .. } => {
                    let Some(Record(_, fields)) = slots[id(0)].take() else {
                        unreachable!()
                    };
                    debug_assert_eq!(fields[0].integer(), tag as i32);
                    if inst.outputs.is_empty() {
                        continue;
                    }
                    Rc::unwrap_or_clone(fields).pop().unwrap()
                }
                Op::Pack => {
                    let Type::Record(ty) = inst.outputs[0].ty else {
                        unreachable!()
                    };
                    let fields = inst
                        .inputs
                        .iter()
                        .map(|v| slots[v.id].take().unwrap())
                        .collect();
                    Record(ty, Rc::new(fields))
                }
                Op::Field { field, .. } => {
                    if let Reference(owner) = get(0) {
                        let Some(Record(_, fields)) = &slots[*owner] else {
                            unreachable!()
                        };
                        fields[field.unwrap()].clone()
                    } else {
                        let Some(Record(_, fields)) = slots[id(0)].take() else {
                            unreachable!()
                        };
                        let mut fields = Rc::unwrap_or_clone(fields);
                        if let Some(i) = field {
                            fields.swap_remove(i)
                        } else {
                            for (out, v) in inst.outputs.iter().zip(fields) {
                                store(slots, out.id, v);
                            }
                            continue;
                        }
                    }
                }
                Op::ContractStart | Op::Begin { .. } => continue,
                Op::LoopTest { until, after } => {
                    if (get(0).integer() != 0) == until {
                        if let Some(debug) = trace.as_deref_mut() {
                            debug.transfer(&inst.inputs[1..], &inst.outputs);
                        }
                        transfer(slots, &inst.inputs[1..], &inst.outputs);
                        pc = after;
                    }
                    continue;
                }
                Op::Repeat { start, first_local } => {
                    // A permutation can read a slot that another move overwrites.
                    // Take every source before replacing any destination.
                    carried.extend(inst.inputs.iter().map(|v| slots[v.id].take().unwrap()));
                    slots.truncate(first_local);
                    for (to, value) in inst.outputs.iter().zip(carried.drain(..)) {
                        slots[to.id] = Some(value);
                    }
                    if let Some(debug) = trace.as_deref_mut() {
                        debug.transfer(&inst.inputs, &inst.outputs);
                    }
                    pc = start;
                    continue;
                }
                Op::If { otherwise } => {
                    if get(0).integer() == 0 {
                        pc = otherwise;
                    }
                    continue;
                }
                Op::Else { .. } | Op::Then => {
                    if let Some(debug) = trace.as_deref_mut() {
                        debug.transfer(&inst.inputs, &inst.outputs);
                    }
                    transfer(slots, &inst.inputs, &inst.outputs);
                    if let Op::Else { after } = inst.op {
                        pc = after;
                    }
                    continue;
                }
                Op::Binding(binding) => match binding.op {
                    Operation::Crc32 => {
                        let Reference(owner) = get(0) else {
                            unreachable!()
                        };
                        let Some(Owned(text)) = &slots[*owner] else {
                            unreachable!()
                        };
                        self.charge(text.len())?;
                        Int(crate::bindings::checksum(text))
                    }
                    Operation::Image(op) => match self.image_op(op, binding.work, inst, slots)? {
                        Some(v) => v,
                        None => continue,
                    },
                },
                Op::Emit => {
                    self.output.emit(get(0).integer())?;
                    continue;
                }
                Op::Cr => {
                    self.output.cr()?;
                    continue;
                }
                Op::Print => {
                    self.output.number(get(0).integer())?;
                    continue;
                }
                Op::Cell(slot) => Cell(slot),
                Op::BufferCell(slot) => BufferCell(slot),
                Op::TakeBuffer => {
                    let BufferCell(slot) = get(0) else {
                        unreachable!()
                    };
                    Buffer(self.storage.take(*slot)?)
                }
                Op::PutBuffer => {
                    let BufferCell(slot) = *get(1) else {
                        unreachable!()
                    };
                    let Some(Buffer(value)) = slots[id(0)].take() else {
                        unreachable!()
                    };
                    self.storage.put(slot, value);
                    continue;
                }
                Op::Fetch => {
                    let Cell(slot) = get(0) else { unreachable!() };
                    Int(self.storage.cells[*slot])
                }
                Op::Store => {
                    let Cell(slot) = get(1) else { unreachable!() };
                    self.storage.cells[*slot] = get(0).integer();
                    continue;
                }
                Op::Parameter(_) | Op::Splice(_) => unreachable!("unspecialized parameter"),
                Op::Integer(n) => Int(n),
                Op::Text(s) => {
                    self.charge(s.len())?;
                    Text(s.into())
                }
                Op::ReadSlot { borrow: false, .. } | Op::Dup | Op::PeekReturn => get(0).clone(),
                Op::ToReturn | Op::FromReturn => continue,
                Op::Swap => continue,
                Op::Depth => {
                    let height = base + inst.prefix_len;
                    Int(i32::try_from(height).map_err(|_| "stack depth exceeds i32")?)
                }
                Op::Stack(rule) => {
                    for &i in rule.discard {
                        slots[id(i)].take();
                    }
                    for (&i, out) in rule.copy.iter().zip(&inst.outputs[rule.keep.len()..]) {
                        let value = slots[id(i)].as_ref().unwrap().clone();
                        store(slots, out.id, value);
                    }
                    continue;
                }
                Op::Drop => {
                    slots[id(0)].take();
                    continue;
                }
                Op::Add => Int(get(0).integer().wrapping_add(get(1).integer())),
                Op::Multiply => Int(get(0).integer().wrapping_mul(get(1).integer())),
                Op::Unary(op) => Int(unary(op, get(0).integer())),
                Op::Binary(op) => Int(binary(op, get(0).integer(), get(1).integer())?),
                Op::Within => {
                    let (x, low, high) = (get(0).integer(), get(1).integer(), get(2).integer());
                    Int(flag(
                        (x.wrapping_sub(low) as u32) < high.wrapping_sub(low) as u32,
                    ))
                }
                Op::Divide { scaled, result } => {
                    let factor = if scaled { get(1).integer() } else { 1 };
                    let divisor = get(inst.inputs.len() - 1).integer();
                    let (r, q) = division::divide(get(0).integer(), factor, divisor)?;
                    match result {
                        Division::Quotient => Int(q),
                        Division::Remainder => Int(r),
                        Division::Both => {
                            store(slots, inst.outputs[0].id, Int(r));
                            Int(q)
                        }
                    }
                }
                Op::MakeString => {
                    let Text(s) = get(0) else { unreachable!() };
                    self.charge(s.len())?;
                    Owned(Rc::new(s.to_string()))
                }
                Op::NewSequence => {
                    let Type::Sequence(ty) = inst.outputs[0].ty else {
                        unreachable!()
                    };
                    let capacity = get(0).integer();
                    if ty.keyed {
                        Map(ty, self.storage.sequence(capacity, ty.weight as usize)?)
                    } else {
                        Sequence(ty, self.storage.sequence(capacity, ty.weight as usize)?)
                    }
                }
                Op::SequenceLen | Op::Sequence { .. } => {
                    use crate::checker::SequenceOp;
                    let Reference(owner) = *get(0) else {
                        unreachable!()
                    };
                    if matches!(slots[owner], Some(Map(..))) {
                        if let Some(result) = self.map_op(slots, owner, inst)? {
                            store(slots, inst.outputs[0].id, result);
                        }
                        continue;
                    }
                    let operand = inst.inputs.get(1).map(|v| slots[v.id].take().unwrap());
                    let Some(Sequence(_, seq)) = &mut slots[owner] else {
                        unreachable!()
                    };
                    if let Op::Sequence { method, .. } = inst.op {
                        match method {
                            SequenceOp::Capacity => Int(seq.capacity as i32),
                            SequenceOp::Push => {
                                seq.push(self.storage, operand.unwrap())?;
                                continue;
                            }
                            SequenceOp::Pop => seq.pop(self.storage)?,
                            SequenceOp::At => {
                                seq.at(self.storage, operand.unwrap().integer())?.clone()
                            }
                            _ => unreachable!("map methods handled above"),
                        }
                    } else {
                        Int(seq.items.len() as i32)
                    }
                }
                Op::Buffer => Buffer(self.storage.allocate(get(0).integer())?),
                Op::ReadByte | Op::BufferLen => {
                    let Reference(owner) = get(0) else {
                        unreachable!()
                    };
                    let Some(Buffer(b)) = &slots[*owner] else {
                        unreachable!()
                    };
                    if inst.op == Op::BufferLen {
                        Int(b.len())
                    } else {
                        Int(b.read(get(1).integer())?)
                    }
                }
                Op::ByteSpan => {
                    let (Reference(data), Reference(class)) = (get(0), get(1)) else {
                        unreachable!()
                    };
                    let (Some(Buffer(data)), Some(Buffer(class))) = (&slots[*data], &slots[*class])
                    else {
                        unreachable!()
                    };
                    Int(self.storage.byte_span(data, class, get(2).integer())?)
                }
                Op::CopyBytes => {
                    let (Reference(source), Reference(dest)) = (get(0), get(1)) else {
                        unreachable!()
                    };
                    let (from, to, count) = (get(2).integer(), get(3).integer(), get(4).integer());
                    let owners = [*source, *dest];
                    let [Some(Buffer(source)), Some(Buffer(dest))] = slots
                        .get_disjoint_mut(owners)
                        .expect("distinct checked loans")
                    else {
                        unreachable!()
                    };
                    self.storage.copy_range(source, dest, from, to, count)?;
                    continue;
                }
                Op::WriteByte => {
                    let Reference(owner) = *get(0) else {
                        unreachable!()
                    };
                    let (index, value) = (get(1).integer(), get(2).integer());
                    let Some(Buffer(b)) = &mut slots[owner] else {
                        unreachable!()
                    };
                    self.storage.write(b, index, value)?;
                    continue;
                }
                Op::Clone => match get(0) {
                    Buffer(b) => Buffer(self.storage.copy_buffer(b)?),
                    Owned(s) => {
                        self.charge(s.len())?;
                        Owned(Rc::new(s.as_ref().clone()))
                    }
                    Image(img) => {
                        self.charge_image(img.pixels().len())?;
                        Image(Rc::new(img.as_ref().clone()))
                    }
                    _ => unreachable!(),
                },
                Op::ReadSlot { borrow: true, .. } | Op::Borrow | Op::BorrowMut => Reference(id(0)),
                Op::Utf8Bytes | Op::Utf8Byte | Op::Len | Op::Utf8Prefix => {
                    let Reference(owner) = get(0) else {
                        unreachable!()
                    };
                    let Owned(s) = slots[*owner].as_ref().unwrap() else {
                        unreachable!()
                    };
                    if inst.op == Op::Utf8Bytes {
                        Buffer(self.storage.copy_utf8(s)?)
                    } else if inst.op == Op::Utf8Byte {
                        Int(i32::from(
                            *s.as_bytes()
                                .get(get(1).integer() as usize)
                                .ok_or("UTF-8 byte index out of bounds")?,
                        ))
                    } else if inst.op == Op::Len {
                        Int(i32::try_from(s.len()).map_err(|_| "string length exceeds i32")?)
                    } else {
                        let part = s
                            .get(..get(1).integer() as usize)
                            .ok_or("invalid UTF-8 prefix length")?;
                        self.charge(part.len())?;
                        Owned(Rc::new(part.to_owned()))
                    }
                }
                Op::Push | Op::Append => {
                    let owner = match get(0) {
                        Reference(i) => *i,
                        _ => id(0),
                    };
                    let Text(s) = slots[id(1)].take().unwrap() else {
                        unreachable!()
                    };
                    let Some(Owned(text)) = &mut slots[owner] else {
                        unreachable!()
                    };
                    // Detach a previous session snapshot only on the first write.
                    let copy = if Rc::strong_count(text) > 1 {
                        text.len()
                    } else {
                        0
                    };
                    self.charge(copy + s.len())?;
                    Rc::make_mut(text).push_str(&s);
                    if inst.op == Op::Push {
                        continue;
                    }
                    slots[owner].take().unwrap()
                }
                Op::Channel | Op::Send => {
                    let last = inst.inputs.last().unwrap().id;
                    let message = match slots[last].take().unwrap() {
                        Task(index) => channel::Message::Worker(self.jobs[index].take().unwrap()),
                        value => channel::Message::Value(worker::Payload::take(value)?),
                    };
                    if inst.op == Op::Channel {
                        let index = self.channels.len();
                        self.channels.push(channel::Port::pair(message).0);
                        store(slots, inst.outputs[0].id, Port(index));
                        Port(index)
                    } else {
                        let Some(Port(index)) = slots[id(0)] else {
                            unreachable!()
                        };
                        self.channels[index].send(message)?;
                        Port(index)
                    }
                }
                Op::Recv => {
                    let Port(index) = *get(0) else { unreachable!() };
                    self.channels[index].recv()?.unpack()
                }
                Op::Close => {
                    let Port(index) = *get(0) else { unreachable!() };
                    self.channels[index].close(matches!(inst.inputs[0].ty, Type::Receiver(_)))?;
                    continue;
                }
                Op::Join if matches!(inst.inputs[0].ty, Type::Sending(_)) => {
                    let Port(index) = *get(0) else { unreachable!() };
                    self.channels[index].join()?;
                    Port(index)
                }
                Op::Spawn => {
                    let Token { target, .. } = *get(1) else {
                        unreachable!()
                    };
                    let input = worker::Payload::take(slots[id(0)].take().unwrap())?;
                    let words = self.words;
                    let job = tasks::scoped(self.scope.unwrap(), move || {
                        #[cfg(target_arch = "wasm32")]
                        {
                            remote::dispatch(words, target, input)
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            worker::run(words, target, input)
                        }
                    })?;
                    self.jobs.push(Some(job));
                    Task(self.jobs.len() - 1)
                }
                Op::Join => {
                    let Task(index) = *get(0) else { unreachable!() };
                    self.jobs[index].take().unwrap().join()?.unpack()
                }
                Op::Quote(target) => {
                    let Type::Xt(effect) = inst.outputs[0].ty else {
                        unreachable!()
                    };
                    Token { target, effect }
                }
                Op::ContractCheck { post } => {
                    if get(0).integer() != 0 {
                        continue;
                    }
                    let reason = if post {
                        "postcondition failed"
                    } else {
                        "precondition failed"
                    };
                    self.failure = Some(crate::Diagnostic::new(inst.span.clone(), reason));
                    return Err(reason);
                }
                Op::Call(_) | Op::Execute => {
                    let (index, inputs) = if let Op::Call(index) = inst.op {
                        (index, inst.inputs.as_slice())
                    } else {
                        let (token, inputs) = inst.inputs.split_last().unwrap();
                        let Some(Token { target, .. }) = slots[token.id].take() else {
                            unreachable!()
                        };
                        (target, inputs)
                    };
                    let word = &self.words[index];
                    let mut args = inputs.iter().map(|v| slots[v.id].take()).collect();
                    if let Some(debug) = trace.as_deref_mut() {
                        debug.enter(self.words, index, slots, inst);
                    }
                    self.run(
                        &word.instructions,
                        &mut args,
                        depth + 1,
                        base + inst.prefix_len,
                        trace.as_deref_mut(),
                    )
                    .inspect_err(|_| {
                        if let Some(failure) = &mut self.failure {
                            failure.call_span.get_or_insert_with(|| inst.span.clone());
                        }
                    })?;
                    if let Some(debug) = trace.as_deref_mut() {
                        debug.leave();
                    }
                    let Some(result) = word.output else { continue };
                    args[result.id].take().unwrap()
                }
            };
            store(slots, inst.outputs.last().unwrap().id, value);
        }
        Ok(())
    }
}

fn flag(condition: bool) -> i32 {
    -i32::from(condition)
}

fn compare(cmp: Comparison, a: i32, b: i32) -> i32 {
    flag(match cmp {
        Comparison::Equal => a == b,
        Comparison::NotEqual => a != b,
        Comparison::Less => a < b,
        Comparison::Greater => a > b,
        Comparison::LessEqual => a <= b,
        Comparison::GreaterEqual => a >= b,
    })
}

pub(crate) fn unary(op: Unary, a: i32) -> i32 {
    match op {
        Unary::Offset(n) => a.wrapping_add(n),
        Unary::Negate => a.wrapping_neg(),
        Unary::Abs => a.wrapping_abs(),
        Unary::Double => a << 1,
        Unary::Half => a >> 1,
        Unary::Invert => !a,
        Unary::Zero(cmp) => compare(cmp, a, 0),
    }
}

pub(crate) fn binary(op: Binary, a: i32, b: i32) -> Result<i32, &'static str> {
    const BAD_SHIFT: &str = "shift count must be in 0..31";
    Ok(match op {
        Binary::Subtract => a.wrapping_sub(b),
        Binary::Min => a.min(b),
        Binary::Max => a.max(b),
        Binary::Compare(cmp) => compare(cmp, a, b),
        Binary::UnsignedLess => flag((a as u32) < b as u32),
        Binary::UnsignedGreater => flag((a as u32) > b as u32),
        Binary::And => a & b,
        Binary::Or => a | b,
        Binary::Xor => a ^ b,
        Binary::LeftShift => a.checked_shl(b as u32).ok_or(BAD_SHIFT)?,
        Binary::RightShift => (a as u32).checked_shr(b as u32).ok_or(BAD_SHIFT)? as i32,
    })
}

#[cfg(test)]
mod tests;
