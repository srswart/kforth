//! Compile all probes once. Only the harness can reach the appended bodies.
//! Each invocation starts with fresh state, even in a batch of draws.
use super::*;
use crate::checker::Origin;

pub(super) struct Harness<'a> {
    pub words: Vec<Word<'a>>,
    pub first: usize,
    slots: Vec<Vec<Value>>,
}

impl<'a> Harness<'a> {
    pub fn new(module: &CheckedModule<'a>) -> Result<Self, String> {
        if !module.has_tests() {
            return Err("no tests found".into());
        }
        let mut words = module.test_words();
        for word in &mut words {
            word.exported = false;
        }
        let first = words.len();
        let mut slots = Vec::new();
        for (id, probe) in module.suite.probes.iter().enumerate() {
            slots.push(probe.outputs.clone());
            words.push(Word {
                name: "",
                path: format!("__kf_test_{id}"),
                origin: Origin::Quotation,
                declaration: None,
                exported: true,
                inputs: probe.fields.clone(),
                output: None,
                needs_depth: true,
                instructions: probe.instructions.clone(),
            });
        }
        Ok(Self {
            words,
            first,
            slots,
        })
    }

    pub fn results(&self, index: usize) -> Option<&[Value]> {
        Some(&self.slots[index.checked_sub(self.first)?])
    }

    pub fn rust_entry(&self, source: &mut String, target: Target) -> &'static str {
        source.push_str("thread_local! { static RESULTS: std::cell::RefCell<Vec<i32>> = Default::default(); }\n");
        source.push_str("fn probe(id: usize,fields:&[i32]) -> Result<(), &'static str> {\n    tasks::begin(); clear_failure();\n    let mut state = initial();\n");
        if uses_output(&self.words) {
            source.push_str("    OUTPUT.take();\n");
        }
        source.push_str("    match id {\n");
        for id in 0..self.slots.len() {
            let fields = self.words[self.first + id]
                .inputs
                .iter()
                .map(|v| format!("fields[{}], ", v.id))
                .collect::<String>();
            writeln!(
                source,
                "        {id} => word_{}(&mut state, {fields}0),",
                self.first + id
            )
            .unwrap();
        }
        source.push_str("        _ => panic!(\"unknown probe\"),\n    }\n}\n");
        if target == Target::Wasm {
            source.push_str(
                r#"
#[unsafe(no_mangle)]
pub extern "C" fn __kf_slot(i: usize) -> i32 {
    RESULTS.with_borrow(|values| values[i])
}
"#,
            );
            for id in 0..self.slots.len() {
                let inputs = &self.words[self.first + id].inputs;
                let params = inputs
                    .iter()
                    .map(|v| format!("v{}:i32", v.id))
                    .collect::<Vec<_>>()
                    .join(",");
                let args = arguments(inputs, None);
                writeln!(
                    source,
                    r#"#[unsafe(no_mangle)]
pub extern "C" fn __kf_test_{id}({params}) -> i32 {{
    i32::from(probe({id},&[{args}]).is_err())
}}"#
                )
                .unwrap();
            }
            "[lib]\ncrate-type = [\"cdylib\"]"
        } else {
            source.push_str(
                r#"
fn main() {
    let id = std::env::args().nth(1).unwrap().parse().unwrap();
    for tuple in std::env::args().skip(2) {
    let fields=tuple.split_terminator(',').map(|n|n.parse().unwrap()).collect::<Vec<i32>>();
    match probe(id,&fields) {
        Ok(()) => println!("{:?}", RESULTS.take()),
        Err(e @ ("worker startup failed" | "worker panicked" | "task cancelled")) => panic!("{e}"),
        Err(_) if __kf_contract()!=0 => println!("trap contract {} {}",__kf_contract()-1,__kf_call().saturating_sub(1)),
        Err(e) => println!("trap {e}"),
    }
    }
}
"#,
            );
            "[[bin]]\nname = \"program\""
        }
    }
}
