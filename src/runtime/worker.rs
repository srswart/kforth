use super::*;
use crate::syntax::RecordType;

// A session snapshot can still own the original allocation. Never put an
// interpreter Value, including a record's Rc, into a thread message.
pub(super) enum Payload {
    Number(i32),
    Text(String),
    Record(RecordType, Vec<Payload>),
}

impl Payload {
    pub(super) fn take(v: Value) -> Result<Self, &'static str> {
        tasks::transfer(v.text_bytes())?;
        Ok(Self::pack(v))
    }

    fn pack(v: Value) -> Self {
        match v {
            Value::Int(n) => Self::Number(n),
            Value::Owned(s) => Self::Text(Rc::unwrap_or_clone(s)),
            Value::Record(r, fields) => Self::Record(
                r,
                Rc::unwrap_or_clone(fields)
                    .into_iter()
                    .map(Self::pack)
                    .collect(),
            ),
            _ => unreachable!("checked transfer"),
        }
    }

    pub(super) fn unpack(self) -> Value {
        match self {
            Self::Number(n) => Value::Int(n),
            Self::Text(s) => Value::Owned(Rc::new(s)),
            Self::Record(r, fields) => {
                Value::Record(r, Rc::new(fields.into_iter().map(Self::unpack).collect()))
            }
        }
    }
}

pub(super) fn run(
    words: &[Word<'_>],
    target: usize,
    input: Payload,
) -> Result<Payload, &'static str> {
    let mut private = Machine {
        words,
        view: &mut View::default(),
        scope: None,
        jobs: Vec::new(),
        channels: Vec::new(),
        storage: &mut Store::default(),
        output: Default::default(),
        failure: None,
        stage_site: None,
        steps: 100_000,
        image_work: 0,
        bytes: super::TEXT_WORK_LIMIT,
    };
    let word = &words[target];
    let mut slots = vec![Some(input.unpack())];
    private.run(&word.instructions, &mut slots, 0, 0, None)?;
    Payload::take(slots[word.output.unwrap().id].take().unwrap())
}
