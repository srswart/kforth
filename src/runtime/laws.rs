//! Generator v1. Keep the draw order independent of guest behavior and host.
use super::assertions::{Observation, TestReport};
use crate::{
    Diagnostic,
    checker::{CheckedModule, Law},
};

const DRAWS: usize = 256;
const SHRINK_LIMIT: usize = 256;
type Tuple = Vec<i32>;
type Batch<'a> = dyn FnMut(usize, &[Tuple]) -> Result<Vec<Observation>, String> + 'a;

fn draws(width: usize, mut seed: u64) -> Vec<Tuple> {
    let mut edges = vec![i32::MIN, i32::MAX, -1, 0, 1];
    for bit in 0..31 {
        let power = 1i32 << bit;
        for p in [power, -power] {
            for n in [p, p - 1, p + 1] {
                if !edges.contains(&n) {
                    edges.push(n);
                }
            }
        }
    }
    (0..DRAWS)
        .map(|i| {
            (0..width)
                .map(|j| {
                    if i < edges.len() {
                        return edges[(i + 37 * j) % edges.len()];
                    }
                    // SplitMix64, high half. All arithmetic is explicitly wrapping on Wasm too.
                    seed = seed.wrapping_add(0x9e3779b97f4a7c15);
                    let mut z = seed;
                    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
                    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
                    ((z ^ (z >> 31)) >> 32) as i32
                })
                .collect()
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    Pass,
    Discard,
    False,
    Trap { assumption: bool, reason: String },
}
impl Outcome {
    fn failed(&self) -> bool {
        !matches!(self, Self::Pass | Self::Discard)
    }
}

fn flags(
    run: &mut Batch<'_>,
    probe: usize,
    tuples: &[Tuple],
    assumption: bool,
) -> Result<Vec<Outcome>, String> {
    if tuples.is_empty() {
        return Ok(vec![]);
    }
    let result = run(probe, tuples)?;
    if result.len() != tuples.len() {
        return Err("wrong number of law observations".into());
    }
    result
        .into_iter()
        .map(|o| {
            Ok(match o {
                Observation::Trap(reason) => Outcome::Trap { assumption, reason },
                Observation::Stack(v) => match v.as_slice() {
                    [0] if assumption => Outcome::Discard,
                    [0] => Outcome::False,
                    [_] => Outcome::Pass,
                    _ => return Err("invalid law flag".into()),
                },
            })
        })
        .collect()
}

fn evaluate(run: &mut Batch<'_>, law: &Law, tuples: &[Tuple]) -> Result<Vec<Outcome>, String> {
    let Some(probe) = law.assumption else {
        return flags(run, law.body, tuples, false);
    };
    let mut results = flags(run, probe, tuples, true)?;
    let applicable = tuples
        .iter()
        .zip(&results)
        .filter(|(_, r)| **r == Outcome::Pass)
        .map(|(t, _)| t.clone())
        .collect::<Vec<_>>();
    let body = flags(run, law.body, &applicable, false)?;
    for (dst, value) in results
        .iter_mut()
        .filter(|r| **r == Outcome::Pass)
        .zip(body)
    {
        *dst = value;
    }
    Ok(results)
}

fn shrink(
    run: &mut Batch<'_>,
    law: &Law,
    original: &Tuple,
    failure: &Outcome,
) -> Result<Tuple, String> {
    let mut reduced = original.clone();
    let mut left = SHRINK_LIMIT;
    // Give other fields a turn before trying the next smaller neighbor.
    while left > 0 {
        let mut changed = false;
        for field in 0..reduced.len() {
            if left == 0 || reduced[field] == 0 {
                continue;
            }
            let n = reduced[field];
            let mut values = vec![0];
            let mut next = n / 2;
            while next != 0 {
                values.push(next);
                next /= 2;
            }
            values.push(n - n.signum());
            values.sort_by_key(|x| x.unsigned_abs());
            values.dedup();
            let candidates = values
                .into_iter()
                .take(left)
                .map(|v| {
                    let mut t = reduced.clone();
                    t[field] = v;
                    t
                })
                .collect::<Vec<_>>();
            left -= candidates.len();
            let outcomes = evaluate(run, law, &candidates)?;
            let Some(index) = outcomes.iter().position(|r| r == failure) else {
                continue;
            };
            reduced = candidates[index].clone();
            changed = true;
        }
        if !changed {
            break;
        }
    }
    Ok(reduced)
}

fn vacuous(discarded: usize) -> bool {
    discarded * 10 > DRAWS * 9
}

impl CheckedModule<'_> {
    pub(super) fn run_laws(
        &self,
        prefix: usize,
        seed: u64,
        run: &mut Batch<'_>,
        report: &mut TestReport,
    ) -> Result<(), String> {
        for law in self.laws().iter().filter(|l| l.span.start >= prefix) {
            let tuples = draws(law.width, seed);
            let results = evaluate(run, law, &tuples)?;
            let discarded = results.iter().filter(|r| **r == Outcome::Discard).count();
            let applicable = results
                .iter()
                .filter(|r| {
                    !matches!(
                        r,
                        Outcome::Discard
                            | Outcome::Trap {
                                assumption: true,
                                ..
                            }
                    )
                })
                .count();
            let name = &law.name;
            let stats = format!(
                "law `{name}` v1 --seed {seed}: {DRAWS} attempted, {discarded} discarded, {applicable} applicable"
            );
            report.laws.push(stats);
            if let Some((i, failure)) = results.iter().enumerate().find(|(_, r)| r.failed()) {
                let original = &tuples[i];
                let reduced = shrink(run, law, original, failure)?;
                let (class, trap) = match failure {
                    Outcome::Trap { assumption, reason } => (
                        format!(
                            "{} trapped ({reason})",
                            if *assumption { "assumption" } else { "body" }
                        ),
                        Some(reason.as_str()),
                    ),
                    _ => ("false flag".into(), None),
                };
                let msg = format!(
                    "law `{name}` {class}, draw {}, original {original:?}, reduced {reduced:?}, --seed {seed}",
                    i + 1
                );
                report.failures.push(self.failure(&law.span, msg, trap));
            } else if vacuous(discarded) || applicable == 0 {
                report.failures.push(Diagnostic::new(
                    law.span.clone(),
                    format!("vacuous law `{name}`: {discarded} discarded, --seed {seed}"),
                ));
            } else {
                report.passed += 1;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generator_v1_and_strict_discard_limit() {
        let rows = draws(3, 42);
        assert_eq!(rows.len(), 256);
        assert_eq!(rows, draws(3, 42));
        assert_ne!(rows, draws(3, 43));
        assert_eq!(
            rows.iter().take(5).map(|v| v[0]).collect::<Vec<_>>(),
            [i32::MIN, i32::MAX, -1, 0, 1]
        );
        for i in 0..3 {
            for n in [(1 << 30) - 1, 1 << 30, (1 << 30) + 1] {
                assert!(rows.iter().any(|t| t[i] == n));
            }
        }
        assert!(!vacuous(230));
        assert!(vacuous(231));
    }
}
