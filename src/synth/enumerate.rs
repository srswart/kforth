//! Bounded breadth-first enumeration. Reject only impossible stack heights
//! here. The ordinary checker decides types, ownership and privileged effects.
use super::propose::{BATCH, Proposer, Request};
use crate::checker::goals::Program;
use std::collections::VecDeque;

const FRONTIER: usize = 8192;
const DEPTH: usize = 6;
struct Word {
    name: String,
    take: usize,
    give: usize,
}
struct Prefix {
    body: String,
    data: usize,
    saved: usize,
    len: usize,
}
pub(super) struct Enumeration {
    words: Vec<Word>,
    queue: VecDeque<Prefix>,
    output: usize,
    visited: usize,
}
impl Enumeration {
    pub(super) fn new(p: &Program<'_>, n: usize) -> Self {
        let g = &p.input.goals[n];
        let d = &p.input.definitions[g.index];
        let vocab = &p.plans[n].vocab;
        let names = if g.using.is_empty() {
            vocab.keys().cloned().collect::<Vec<_>>()
        } else {
            g.using
                .iter()
                .map(|t| t.value.to_ascii_lowercase())
                .collect()
        };
        let mut words = vec![];
        for name in names {
            let effect = &vocab[&name];
            let effect = effect
                .split_once("( ")
                .map_or(effect.as_str(), |(_, s)| s.trim_end_matches(')'));
            // Overloads with identical heights (e.g. len on String and
            // Buffer) describe one prefix, not a series of effects.
            let mut heights = vec![];
            for variant in effect.split(" | ") {
                if let Some((a, b)) = variant.split_once("--") {
                    let shape = (a.split_whitespace().count(), b.split_whitespace().count());
                    if !heights.contains(&shape) {
                        heights.push(shape);
                    }
                }
            }
            for (take, give) in heights {
                words.push(Word {
                    name: name.clone(),
                    take,
                    give,
                });
            }
        }
        if g.using.is_empty() {
            for value in ["0", "1", "-1"] {
                words.push(Word {
                    name: value.into(),
                    take: 0,
                    give: 1,
                });
            }
        }
        Self {
            words,
            queue: VecDeque::from([Prefix {
                body: String::new(),
                data: d.inputs.len(),
                saved: 0,
                len: 0,
            }]),
            output: usize::from(d.output.is_some()),
            visited: 0,
        }
    }
}
impl Iterator for Enumeration {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        while self.visited < 65536 {
            let p = self.queue.pop_front()?;
            self.visited += 1;
            if p.len < DEPTH {
                for word in &self.words {
                    if self.queue.len() >= FRONTIER {
                        break;
                    }
                    if p.data < word.take {
                        continue;
                    }
                    let saved = match word.name.as_str() {
                        ">r" => p.saved + 1,
                        "r>" | "r@" if p.saved == 0 => continue,
                        "r>" => p.saved - 1,
                        _ => p.saved,
                    };
                    if saved > DEPTH - p.len - 1 {
                        continue;
                    }
                    let mut body = p.body.clone();
                    if !body.is_empty() {
                        body.push(' ');
                    }
                    body.push_str(&word.name);
                    if body.len() <= 2048 {
                        self.queue.push_back(Prefix {
                            body,
                            data: p.data - word.take + word.give,
                            saved,
                            len: p.len + 1,
                        });
                    }
                }
            }
            if p.saved == 0 && p.data == self.output {
                return Some(p.body);
            }
        }
        None
    }
}
impl Proposer for Enumeration {
    fn propose(&mut self, _: &Request) -> Result<Vec<String>, String> {
        Ok(self.by_ref().take(BATCH).collect())
    }
    fn ordered(&self) -> bool {
        true
    }
}
