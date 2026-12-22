//! Simultaneous copies among distinct callee-saved destinations. None names
//! the emitter's reserved scalar scratch, never an allocated home.
pub(super) fn schedule(
    moves: &mut Vec<(Option<u8>, u8)>,
    mut emit: impl FnMut(Option<u8>, Option<u8>),
) {
    while !moves.is_empty() {
        if let Some(i) = moves
            .iter()
            .position(|&(_, dst)| !moves.iter().any(|&(src, _)| src == Some(dst)))
        {
            let (src, dst) = moves.swap_remove(i);
            emit(src, Some(dst));
        } else {
            // Every destination is still needed as a source. Save one old
            // value; draining its dependents frees the scratch before the next cycle.
            let saved = Some(moves[0].1);
            emit(saved, None);
            for (src, _) in moves.iter_mut() {
                if *src == saved {
                    *src = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_simultaneous_moves_preserve_cycles_fanout_and_identities() {
        for encoding in 0..256 {
            let inputs = std::array::from_fn::<_, 4, _>(|i| ((encoding >> (i * 2)) & 3) as u8);
            let mut moves = Vec::new();
            for (dst, src) in inputs.into_iter().enumerate() {
                if usize::from(src) != dst {
                    moves.push((Some(src), dst as u8));
                }
            }
            let mut regs = [0, 1, 2, 3, 255];
            schedule(&mut moves, |src, dst| {
                regs[usize::from(dst.unwrap_or(4))] = regs[usize::from(src.unwrap_or(4))]
            });
            assert_eq!(regs[..4], inputs);
        }
    }
}
