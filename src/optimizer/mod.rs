//! Direct lowering retains one logical site for each executed checked instruction.
//! A synthetic scalar transfer has no source cost. Public word IDs never change.
mod inline;
mod scalar;
#[cfg(test)]
mod tests;
#[cfg(any(test, debug_assertions))]
mod validate;

use crate::checker::{Instruction, Op, Value, Word};

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum Level {
    #[default]
    Zero,
    One,
}

pub(crate) const MODULE_GROWTH: usize = 4096;

#[derive(Clone, Debug)]
pub(crate) struct Site<'a> {
    pub source: Option<(usize, usize)>,
    pub original: Option<Op<'a>>,
    pub weight: u32,
    pub immediate: Option<i32>,
}

#[derive(Clone)]
pub(crate) struct Lowered<'a> {
    pub word: Word<'a>,
    pub sites: Vec<Site<'a>>,
}

impl<'a> Lowered<'a> {
    pub fn new(
        words: &[Word<'a>],
        id: usize,
        level: Level,
        roots: &[Value],
        remaining: &mut usize,
    ) -> Result<Self, String> {
        let source = &words[id];
        let mut word = source.clone();
        word.instructions.clear();
        let mut plan = Self {
            word,
            sites: Vec::new(),
        };
        let mut next = slots(source);
        inline::expand(
            &mut plan,
            words,
            id,
            inline::Placement::default(),
            level,
            &mut next,
            remaining,
        )?;
        if level == Level::One {
            #[cfg(any(test, debug_assertions))]
            let original = plan.clone();
            scalar::simplify(&mut plan, roots);
            #[cfg(any(test, debug_assertions))]
            validate::scalar_pass(&original, &plan, roots)?;
        }
        Ok(plan)
    }

    fn push(&mut self, inst: Instruction<'a>, original: Option<Op<'a>>, weight: u32) {
        self.word.instructions.push(inst);
        self.sites.push(Site {
            source: None,
            original,
            weight,
            immediate: None,
        });
    }
}

fn slots(word: &Word<'_>) -> usize {
    word.inputs
        .iter()
        .chain(&word.output)
        .chain(
            word.instructions
                .iter()
                .flat_map(|i| i.inputs.iter().chain(&i.outputs)),
        )
        .map(|v| v.id + 1)
        .max()
        .unwrap_or(0)
}

// A retained logical site may have no physical action. Both emitters already
// represent a checked SWAP by value numbering alone.
fn omit(inst: &mut Instruction<'_>) {
    inst.op = Op::Swap;
    inst.inputs.clear();
    inst.outputs.clear();
}
