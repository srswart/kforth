//! A loop edge redefines its carried values together. On a straight path to
//! that edge an old value can die before its replacement has been computed.
use crate::checker::{Instruction, Op, Word};
use std::collections::{HashMap, HashSet};

pub(super) struct Preferences {
    pub header: Vec<Option<usize>>,
    pub straight: Vec<bool>,
}

impl Preferences {
    pub fn new(word: &Word<'_>, ranges: &mut [(usize, usize)]) -> Self {
        let mut prefs = Self {
            header: vec![None; ranges.len()],
            straight: vec![false; word.instructions.len()],
        };
        let mut enclosing = Vec::new();
        let mut straight_start = None;
        for (pc, i) in word.instructions.iter().enumerate() {
            match i.op {
                Op::Begin { .. } => {
                    enclosing.push(pc);
                    straight_start = Some(pc + 1);
                }
                Op::If { .. } | Op::Else { .. } | Op::Then => straight_start = None,
                Op::Repeat { start, .. } => {
                    enclosing.pop();
                    if straight_start == Some(start) {
                        prefs.straight[start..pc].fill(true);
                        prefs.back_edge(word, start, pc, enclosing.last().copied(), ranges);
                    }
                    straight_start = None;
                }
                _ => (),
            }
        }
        prefs
    }

    fn back_edge(
        &mut self,
        word: &Word<'_>,
        start: usize,
        pc: usize,
        parent: Option<usize>,
        ranges: &mut [(usize, usize)],
    ) {
        let edge = &word.instructions[pc];
        let sources: HashSet<_> = edge.inputs.iter().map(|v| v.id).collect();
        let mut last = HashMap::new();
        for dst in &edge.outputs {
            let Some(&(first, end)) = ranges.get(dst.id) else {
                continue;
            };
            // Values live after exit, carried around a parent, or needed as a
            // source of this parallel copy retain their conservative interval.
            if first <= start
                && end == pc + 1
                && !sources.contains(&dst.id)
                && parent.is_none_or(|p| first > p + 1)
            {
                last.insert(dst.id, None);
            }
        }
        for (pos, inst) in word.instructions[start..pc].iter().enumerate() {
            for v in inst.inputs.iter().chain(&inst.outputs) {
                if let Some(end) = last.get_mut(&v.id) {
                    *end = Some(start + pos + 1);
                }
            }
        }
        for (src, dst) in edge.inputs.iter().zip(&edge.outputs) {
            if let Some(&Some(end)) = last.get(&dst.id) {
                ranges[dst.id].1 = end;
                self.header[src.id] = Some(dst.id);
            }
        }
    }

    pub fn scalar_input<'a>(
        &self,
        position: usize,
        id: usize,
        code: &'a [Instruction<'a>],
    ) -> Option<&'a Instruction<'a>> {
        let pc = position.checked_sub(1)?;
        if !self.straight.get(pc).copied().unwrap_or(false) {
            return None;
        }
        let i = &code[pc];
        // These instructions read their scalar operands before writing a
        // single result. Aggregate copies, calls and fixed multi-results do not qualify.
        (matches!(
            i.op,
            Op::Unary(_) | Op::Binary(_) | Op::Add | Op::Multiply | Op::Dup | Op::PeekReturn
        ) && i.outputs.last().is_some_and(|v| v.id == id))
        .then_some(i)
    }
}
