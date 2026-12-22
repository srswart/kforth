//! Require a checked witness in the same corpus the host runner executes.
use super::{BUILTINS, Declaration, Op, Origin, bindings};
use crate::{check, libraries};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path};

fn sources(dir: &Path, paths: &mut BTreeSet<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, paths);
        } else if path.extension().is_some_and(|ext| ext == "kf") {
            paths.insert(path.to_str().unwrap().replace('\\', "/"));
        }
    }
}

// The exhaustive match makes a new variant a compile error until classified.
// The set difference then requires at least one example of each classification.
macro_rules! require_variants {
    ($items:expr, $($pattern:pat),+ $(,)?) => {{
        let expected = BTreeSet::from([$(stringify!($pattern)),+]);
        let seen: BTreeSet<_> = $items.map(|item| match item {
            $($pattern => stringify!($pattern)),+
        }).collect();
        assert_eq!(seen, expected, "missing {:?}", &expected - &seen);
        seen.len()
    }};
}

#[test]
fn portable_vocabulary() {
    let inventory: Value =
        serde_json::from_str(include_str!("../../tests/inventory.json")).unwrap();
    let graphs = inventory["libraries"].as_object().unwrap();
    let mut roots = BTreeSet::new();
    for dir in ["examples", "tests/fixtures", "stdlib"] {
        sources(Path::new(dir), &mut roots);
    }
    for key in inventory["rejected"].as_object().unwrap().keys() {
        assert!(roots.remove(&format!("tests/fixtures/{key}.kf")));
    }
    for file in inventory["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .chain(graphs.values().flat_map(|v| v.as_array().unwrap()))
    {
        roots.remove(file.as_str().unwrap());
    }
    let ui = inventory["interactive"].as_str().unwrap();
    assert!(roots.remove(ui));
    let programs: Vec<_> = roots
        .iter()
        .map(|path| {
            let libs: Vec<_> = graphs
                .get(path)
                .into_iter()
                .flat_map(|v| v.as_array().unwrap())
                .map(|v| fs::read_to_string(v.as_str().unwrap()).unwrap())
                .collect();
            let source = fs::read_to_string(path).unwrap();
            let source = if path == inventory["goals"].as_str().unwrap() {
                let update = crate::synth::solve(&source, None, None, None, 0, || false).unwrap();
                crate::synth::Solutions::open(&source, Some(&update.lock))
                    .unwrap()
                    .materialize(&source)
                    .unwrap()
            } else {
                source
            };
            libraries::assemble(
                &source,
                &libs.iter().map(String::as_str).collect::<Vec<_>>(),
            )
            .unwrap()
            .to_string()
        })
        .collect();
    let modules: Vec<_> = programs.iter().map(|s| check(s).unwrap()).collect();
    let interactive = fs::read_to_string(ui).unwrap();
    let session = check(&interactive).unwrap();
    let controls = || {
        session
            .words()
            .iter()
            .flat_map(|w| w.instructions.iter().map(|i| i.op))
            .filter(|op| matches!(op, Op::Ui(_)))
    };
    let words = || modules.iter().flat_map(|m| m.compiled_words());
    let ops = || words().flat_map(|w| w.instructions.iter().map(|i| i.op));
    let kinds = require_variants!(
        ops().chain(controls()),
        Op::NewSequence,
        Op::SequenceLen,
        Op::Sequence { .. },
        Op::Variant { .. },
        Op::VariantTag { .. },
        Op::VariantPayload { .. },
        Op::Pack,
        Op::Field { .. },
        Op::Cell(_),
        Op::BufferCell(_),
        Op::TakeBuffer,
        Op::PutBuffer,
        Op::Fetch,
        Op::Buffer,
        Op::BufferLen,
        Op::ReadByte,
        Op::CopyBytes,
        Op::ByteSpan,
        Op::Utf8Bytes,
        Op::Utf8Byte,
        Op::Utf8Prefix,
        Op::WriteByte,
        Op::Store,
        Op::Parameter(_),
        Op::Splice(_),
        Op::Integer(_),
        Op::Text(_),
        Op::Binding(_),
        Op::Ui(_),
        Op::MakeString,
        Op::Append,
        Op::Clone,
        Op::Borrow,
        Op::BorrowMut,
        Op::Push,
        Op::Len,
        Op::Dup,
        Op::Swap,
        Op::ToReturn,
        Op::FromReturn,
        Op::PeekReturn,
        Op::Stack(_),
        Op::Depth,
        Op::Emit,
        Op::Cr,
        Op::Print,
        Op::ContractStart,
        Op::ReadSlot { .. },
        Op::ContractCheck { .. },
        Op::Drop,
        Op::Add,
        Op::Multiply,
        Op::Unary(_),
        Op::Binary(_),
        Op::Within,
        Op::Divide { .. },
        Op::If { .. },
        Op::Else { .. },
        Op::Then,
        Op::Begin { .. },
        Op::LoopTest { .. },
        Op::Repeat { .. },
        Op::Call(_),
        Op::Quote(_),
        Op::Execute,
        Op::Channel,
        Op::Send,
        Op::Recv,
        Op::Close,
        Op::Spawn,
        Op::Join,
    );
    let origins = require_variants!(
        words().map(|w| &w.origin),
        Origin::Generic(_),
        Origin::Instance,
        Origin::Sequence(_),
        Origin::Enum(_),
        Origin::Record(_),
        Origin::Source,
        Origin::Computed(_),
        Origin::Quotation,
        Origin::Compiler(_),
        Origin::Library,
        Origin::Template(_),
        Origin::Generated { .. },
    );
    let declarations = require_variants!(
        words().filter_map(|w| w.declaration),
        Declaration::Constant(_),
        Declaration::Variable(_),
        Declaration::Buffer(_),
    );
    // Equal constants can also come from literals. Require the checked spelling.
    let missing: Vec<_> = BUILTINS
        .iter()
        .filter(|b| {
            if matches!(b.3, Op::Ui(_)) {
                return !controls().any(|op| op == b.3);
            }
            !modules.iter().zip(&programs).any(|(m, source)| {
                m.compiled_words()
                    .iter()
                    .filter(|w| !matches!(w.origin, Origin::Library))
                    .flat_map(|w| &w.instructions)
                    .any(|i| i.op == b.3 && source[i.span.clone()].eq_ignore_ascii_case(b.0))
            })
        })
        .map(|b| b.0)
        .collect();
    assert!(missing.is_empty(), "uncovered builtins: {missing:?}");
    for binding in bindings::all() {
        assert!(
            ops().any(|op| op == Op::Binding(binding)),
            "{}",
            binding.name
        );
    }
    println!(
        "{kinds} operations, {origins} origins, {declarations} declarations, {} builtins, {} bindings",
        BUILTINS.len(),
        bindings::all().count()
    );
}
