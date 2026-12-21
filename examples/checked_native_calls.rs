// Run against the checked, public fixtures in the Linux qualification report.
use kforth::checker::Op;
use std::{collections::BTreeSet, env, fs};

fn main() {
    println!("fixture\tcaller_id\tcaller\toperation\ttarget_id\ttarget");
    for path in env::args().skip(1) {
        let text = fs::read_to_string(&path).unwrap();
        let module = kforth::check(&text).unwrap();
        let words = module.linked_words();
        let mut seen = BTreeSet::new();
        let mut todo = vec![words.iter().position(|w| w.path == "main").unwrap()];
        while let Some(id) = todo.pop() {
            if !seen.insert(id) {
                continue;
            }
            for inst in &words[id].instructions {
                let (op, target) = match inst.op {
                    Op::Call(target) => ("call", target),
                    Op::Quote(target) => ("quote", target),
                    _ => continue,
                };
                println!(
                    "{path}\t{id}\t{}\t{op}\t{target}\t{}",
                    words[id].path, words[target].path
                );
                todo.push(target);
            }
        }
    }
}
