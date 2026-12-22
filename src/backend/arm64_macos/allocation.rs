//! Conservative live intervals for the structured native CFG. An interval spans
//! every path between mentions, including named values saved on the return stack.
use super::NativeMachine;
use crate::{
    checker::{Op, Value, Word},
    syntax::Type,
};

#[derive(Default)]
pub(super) struct Allocation {
    slots: Vec<Option<u8>>,
    pub used: usize,
}

impl Allocation {
    pub fn new(word: &Word<'_>, results: &[Value], machine: NativeMachine) -> Self {
        let capacity = if machine == NativeMachine::LinuxX86_64 {
            5
        } else {
            10
        };
        let mut ranges = Vec::new();
        let mut touch = |v: Value, pc| {
            if v.ty != Type::I32 {
                return;
            }
            if v.id >= ranges.len() {
                ranges.resize(v.id + 1, (usize::MAX, 0));
            }
            let range = &mut ranges[v.id];
            range.0 = range.0.min(pc);
            range.1 = pc;
        };
        for &v in &word.inputs {
            touch(v, 0);
        }
        let code = &word.instructions;
        let mut loops = vec![None; code.len() + 2];
        for (pc, i) in code.iter().enumerate() {
            for &v in i.inputs.iter().chain(&i.outputs) {
                touch(v, pc + 1);
            }
            if let Op::Repeat { start, .. } = i.op {
                loops[start + 1] = Some(pc + 1);
            }
        }
        for &v in results {
            touch(v, code.len() + 1);
        }
        let mut ids: Vec<_> = (0..ranges.len())
            .filter(|&id| ranges[id].0 != usize::MAX)
            .collect();
        ids.sort_unstable_by_key(|&id| ranges[id].1);
        let mut ids_by_end = ids.iter().copied().peekable();
        let mut nested = Vec::<(usize, usize)>::new();
        // A value already live at a loop header can be read on *every* trip.
        // Extend through the outermost enclosing back edge crossed by its range.
        for (pc, end) in loops.into_iter().enumerate() {
            while nested.last().is_some_and(|&(_, end)| end < pc) {
                nested.pop();
            }
            if let Some(end) = end {
                nested.push((pc, end));
            }
            while let Some(&id) = ids_by_end.peek() {
                if ranges[id].1 != pc {
                    break;
                }
                let index = nested.partition_point(|&(start, _)| start < ranges[id].0);
                if let Some(&(_, end)) = nested.get(index) {
                    ranges[id].1 = end;
                }
                ids_by_end.next();
            }
        }
        let prefs = super::loop_homes::Preferences::new(word, &mut ranges);
        ids.sort_unstable_by_key(|&id| (ranges[id].0, id));
        let mut slots = vec![None; ranges.len()];
        let mut active = vec![None::<usize>; capacity];
        let mut used = 0;
        for id in ids {
            let (start, end) = ranges[id];
            let scalar = prefs.scalar_input(start, id, code);
            let available = |r: &Option<usize>| {
                r.is_none_or(|v| {
                    ranges[v].1 < start
                        || (ranges[v].1 == start
                            && scalar.is_some_and(|i| i.inputs.iter().any(|a| a.id == v)))
                })
            };
            let header = prefs.header[id].and_then(|h| slots[h]);
            let operand = scalar
                .and_then(|i| i.inputs.first())
                .and_then(|v| slots[v.id]);
            let free = [header, operand]
                .into_iter()
                .flatten()
                .map(usize::from)
                .find(|&r| available(&active[r]))
                .or_else(|| active.iter().position(available));
            let reg = free.or_else(|| {
                let (reg, &old) = active
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, v)| ranges[v.unwrap()].1)?;
                let old = old?;
                if ranges[old].1 <= end {
                    return None;
                }
                slots[old] = None;
                Some(reg)
            });
            if let Some(reg) = reg {
                active[reg] = Some(id);
                slots[id] = Some(reg as u8);
                used = used.max(reg + 1);
            }
        }
        Self { slots, used }
    }
    pub fn reg(&self, slot: usize) -> Option<u8> {
        self.slots.get(slot).copied().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::optimizer::{Level, Lowered, MODULE_GROWTH};

    #[test]
    fn saved_input_interferes_with_later_temporaries_on_every_iteration() {
        let module =
            crate::check(include_str!("../../../tests/bench/native-registers.kf")).unwrap();
        let words = module.linked_words();
        let id = words
            .iter()
            .position(|w| w.name == "invariant-loop")
            .unwrap();
        let mut budget = MODULE_GROWTH;
        let word = Lowered::new(
            words,
            id,
            Level::One,
            words[id].output.as_slice(),
            &mut budget,
        )
        .unwrap()
        .word;
        let saved = word.inputs[0];
        let back = word
            .instructions
            .iter()
            .position(|i| matches!(i.op, Op::Repeat { .. }))
            .unwrap();
        let last_use = word.instructions[..=back]
            .iter()
            .rposition(|i| i.inputs.contains(&saved))
            .unwrap();
        assert!(last_use < back);
        let registers = Allocation::new(&word, word.output.as_slice(), NativeMachine::MacArm64);
        let live = registers.reg(saved.id).unwrap();
        let later = word.instructions[last_use + 1..=back]
            .iter()
            .flat_map(|i| &i.outputs)
            .filter(|v| v.id != saved.id);
        assert!(later.clone().count() > 0);
        assert!(later.into_iter().all(|v| registers.reg(v.id) != Some(live)));
    }

    #[test]
    fn xorshift_reuses_all_three_back_edge_homes() {
        let checked = crate::check(include_str!("../../../bench/kf/xorshift.kf")).unwrap();
        let words = checked.erased().linked_words();
        let id = words.iter().position(|w| w.name == "main").unwrap();
        let mut budget = MODULE_GROWTH;
        let word = Lowered::new(
            words,
            id,
            Level::One,
            words[id].output.as_slice(),
            &mut budget,
        )
        .unwrap()
        .word;
        let edge = word
            .instructions
            .iter()
            .find(|i| matches!(i.op, Op::Repeat { .. }))
            .unwrap();
        let alloc = Allocation::new(&word, word.output.as_slice(), NativeMachine::MacArm64);
        assert_eq!(edge.inputs.len(), 3);
        for (src, dst) in edge.inputs.iter().zip(&edge.outputs) {
            assert!(alloc.reg(src.id).is_some());
            assert_eq!(alloc.reg(src.id), alloc.reg(dst.id));
        }
    }
}
