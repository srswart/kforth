//! Lower checked words to a Rust package or an experimental Wasm module. No I/O.

mod arm64_macos;
#[path = "../component/mod.rs"]
mod component;
pub use arm64_macos::{
    NativeMachine, emit_arm64_macos, emit_arm64_tests, emit_native, emit_native_optimized,
    emit_native_tests, emit_native_tests_optimized, emit_native_with_steps,
};
mod dependencies;
mod direct;
mod harness;
use crate::bindings::{ImageOp, Operation};
use crate::checker::{Binary, CheckedModule, Comparison, Division, Op, Unary, Value, Word};
use crate::syntax::{Declaration, Resource, Type};
pub use direct::{
    emit_wasm, emit_wasm_checked, emit_wasm_optimized, emit_wasm_tests, emit_wasm_tests_optimized,
};
use std::collections::HashSet;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Native,
    Wasm,
    Wasi,
}

/// Step allowance embedded in a standalone command. Hosted entries keep their own policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandSteps {
    #[default]
    Unlimited,
    Finite(u64),
}

impl CommandSteps {
    fn limit(self) -> Option<u64> {
        match self {
            Self::Unlimited => None,
            Self::Finite(limit) => Some(limit),
        }
    }
}

impl Target {
    pub fn name(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Wasm => "wasm",
            Self::Wasi => "wasi",
        }
    }

    pub fn rust_target(self) -> Option<&'static str> {
        match self {
            Self::Native => None,
            Self::Wasm => Some("wasm32-unknown-unknown"),
            Self::Wasi => Some("wasm32-wasip1"),
        }
    }
}

/// Write these files as Cargo.toml, Cargo.lock and program.rs in the same directory.
#[derive(Debug)]
pub struct Package {
    pub manifest: String,
    pub lockfile: String,
    pub source: String,
}

fn uses_output(words: &[Word<'_>]) -> bool {
    words
        .iter()
        .filter(|w| w.emitted())
        .flat_map(|w| &w.instructions)
        .any(|i| matches!(i.op, Op::Emit | Op::Cr | Op::Print))
}

/// Only task-enabled entries may observe their submission's cancellation flag.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TaskChecks {
    None,
    PollOnly,
    Counted,
}

impl TaskChecks {
    fn for_program(active: bool, count_steps: bool) -> Self {
        match (active, count_steps) {
            (false, _) => Self::None,
            (true, false) => Self::PollOnly,
            (true, true) => Self::Counted,
        }
    }

    fn helper(self, op: Op<'_>) -> Option<&'static str> {
        match self {
            Self::Counted => Some("tick"),
            Self::PollOnly
                if matches!(
                    op,
                    Op::Repeat { .. } | Op::Call(_) | Op::Execute | Op::Spawn
                ) =>
            {
                Some("poll_cancelled")
            }
            _ => None,
        }
    }
}

/// Each positive entry pays for that many original instructions on this path.
/// Only pure scalar prefixes may move ahead of their individual charge sites.
/// Control markers stand alone since another edge can enter or leave there.
pub(crate) fn charge_groups(word: &Word<'_>) -> Vec<u32> {
    let mut groups = vec![0; word.instructions.len()];
    let mut start = 0;
    while start < groups.len() {
        let width = word.instructions[start..]
            .iter()
            .take_while(|inst| match inst.op {
                Op::Integer(_)
                | Op::Add
                | Op::Multiply
                | Op::Unary(_)
                | Op::Within
                | Op::Depth
                | Op::Quote(_)
                | Op::Swap
                | Op::ToReturn
                | Op::FromReturn => true,
                Op::Binary(op) => !matches!(op, Binary::LeftShift | Binary::RightShift),
                Op::Stack(_) | Op::Drop | Op::Dup | Op::PeekReturn => {
                    inst.inputs.iter().all(|v| v.ty == Type::I32)
                }
                _ => false,
            })
            .count()
            .max(1);
        groups[start] = width.try_into().expect("word fits in a source file");
        start += width;
    }
    groups
}

fn uses_tasks(words: &[Word<'_>]) -> bool {
    words.iter().filter(|w| w.emitted()).any(|w| {
        w.instructions
            .iter()
            .any(|i| matches!(i.op, Op::Spawn | Op::Channel))
    })
}

fn uses_sequences(words: &[Word<'_>]) -> bool {
    words
        .iter()
        .any(|w| matches!(w.origin, crate::checker::Origin::Sequence(_)))
}

fn uses_buffers(words: &[Word<'_>]) -> bool {
    words.iter().any(|w| w.mentions_type(Type::Buffer))
}

fn storage_declarations(words: &[Word<'_>]) -> (Vec<i32>, Vec<i32>) {
    let cells: Vec<_> = words
        .iter()
        .filter_map(|word| match word.declaration {
            Some(Declaration::Variable(n)) => Some(n),
            _ => None,
        })
        .collect();
    let lengths: Vec<_> = words
        .iter()
        .filter_map(|w| match w.declaration {
            Some(Declaration::Buffer(n)) => Some(n),
            _ => None,
        })
        .collect();
    (cells, lengths)
}

pub fn emit(module: &CheckedModule<'_>, target: Target) -> Result<Package, String> {
    emit_checked(module, target, Contracts::Off)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Contracts {
    #[default]
    Off,
    Trap,
}
impl Contracts {
    fn select<'m, 'a>(self, module: &'m CheckedModule<'a>) -> &'m CheckedModule<'a> {
        match self {
            Self::Off => module.erased(),
            Self::Trap => module,
        }
    }
}
fn has_contracts(words: &[Word<'_>]) -> bool {
    words
        .iter()
        .flat_map(|w| &w.instructions)
        .any(|i| matches!(i.op, Op::ContractCheck { .. }))
}
pub fn emit_checked(
    module: &CheckedModule<'_>,
    target: Target,
    contracts: Contracts,
) -> Result<Package, String> {
    emit_with_steps(module, target, contracts, CommandSteps::Unlimited)
}

pub fn emit_with_steps(
    module: &CheckedModule<'_>,
    target: Target,
    contracts: Contracts,
    steps: CommandSteps,
) -> Result<Package, String> {
    if target == Target::Wasm && steps != CommandSteps::Unlimited {
        return Err("step overrides require a command target".into());
    }
    emit_package(
        contracts.select(module).compiled_words(),
        target,
        None,
        steps,
    )
}

/// Build the private, per-expression harness. Tests do not need a main or exports.
pub fn emit_tests(module: &CheckedModule<'_>, target: Target) -> Result<Package, String> {
    let tests = harness::Harness::new(module)?;
    emit_package(&tests.words, target, Some(&tests), CommandSteps::Unlimited)
}

fn emit_package(
    words: &[Word<'_>],
    target: Target,
    tests: Option<&harness::Harness<'_>>,
    steps: CommandSteps,
) -> Result<Package, String> {
    if words
        .iter()
        .flat_map(|w| &w.instructions)
        .any(|i| matches!(i.op, Op::Ui(_)))
    {
        return Err("UI words require an interactive browser session".into());
    }
    let output = uses_output(words);
    let mut source = String::from("#![allow(dead_code, unused_variables)]\n");
    if words
        .iter()
        .filter(|w| w.emitted())
        .flat_map(|w| &w.instructions)
        .any(|i| matches!(i.op, Op::Divide { .. }))
    {
        source.push_str(include_str!("../runtime/division.rs"));
    }
    if output {
        source.push_str(include_str!("../runtime/output.rs"));
        source.push_str(
            "thread_local! { static OUTPUT: std::cell::RefCell<Output> = Default::default(); }\n",
        );
        if target == Target::Wasm {
            source.push_str(include_str!("output.rs"));
        }
    }
    let (cells, lengths) = storage_declarations(words);
    let owned_exports = tests.is_none() && words.iter().any(component::owned);
    if owned_exports && target != Target::Wasm {
        return Err("owned exports require --target wasm".into());
    }
    if owned_exports {
        component::runtime(&mut source);
    }
    let concurrent = owned_exports || tests.is_some() || uses_tasks(words) || has_contracts(words);
    let command = tests.is_none() && target != Target::Wasm;
    let checks = TaskChecks::for_program(
        concurrent || (command && steps.limit().is_some()),
        !command || steps.limit().is_some(),
    );
    if checks != TaskChecks::None {
        source.push_str(include_str!("contracts.rs"));
        if target == Target::Wasm && has_contracts(words) {
            source.push_str(
                r#"
#[unsafe(export_name="__kf_contract")]
pub extern "C" fn failed_site()->usize{__kf_contract()}
#[unsafe(export_name="__kf_call")]
pub extern "C" fn failed_call()->usize{__kf_call()}
"#,
            );
        }
        source.push_str("mod tasks {\n");
        source.push_str(include_str!("../runtime/tasks.rs"));
        source.push_str("}\nmod channel {\n");
        source.push_str(include_str!("../runtime/channel.rs"));
        source.push_str("}\n");
    }
    // A bad boundary must unwind owned strings before the export traps.
    let prefixes = words.iter().filter(|w| w.emitted()).any(|w| {
        w.instructions
            .iter()
            .any(|i| matches!(i.op, Op::Utf8Prefix | Op::Utf8Byte))
    });
    let managed = checks != TaskChecks::None
        || !cells.is_empty()
        || !lengths.is_empty()
        || uses_buffers(words)
        || uses_sequences(words)
        || prefixes;
    if managed {
        source.push_str(include_str!("../runtime/storage.rs"));
        writeln!(
            source,
            r#"fn initial() -> Store {{
    let mut state = Store {{ cells: vec!{cells:?}, ..Store::default() }};
    state.initialize({lengths:?}.into_iter()).expect("checked initial buffers");
    state.begin();
    state
}}"#
        )
        .unwrap();
        if target == Target::Wasm {
            source.push_str("thread_local! { static SAVED: std::cell::RefCell<Store> = std::cell::RefCell::new(initial()); }\n");
        }
    }
    let dependencies = dependencies::Dependencies::collect(words);
    if dependencies.crc32() {
        source.push_str(include_str!("../bindings/crc32.rs"));
    }
    if dependencies.images {
        source.push_str("mod image {\n");
        source.push_str(include_str!("../../crates/kforth-image/src/lib.rs"));
        source.push_str("\n}\n");
    }
    for (index, word) in words.iter().enumerate() {
        if let crate::checker::Origin::Sequence(item) = word.origin {
            let mut element = rust_type(item);
            if word.output.unwrap().ty.is_map() {
                element = format!("(String, {element})");
            }
            writeln!(
                source,
                "type {} = Sequence<{}>;",
                rust_type(word.output.unwrap().ty),
                element
            )
            .unwrap();
        }
        if let crate::checker::Origin::Enum(variants) = &word.origin {
            let ty = word.output.unwrap().ty;
            if ty.is_copy() {
                source.push_str("#[derive(Clone,Copy)]\n");
            }
            writeln!(source, "enum {} {{", rust_type(ty)).unwrap();
            for (tag, variant) in variants.iter().enumerate() {
                let payload = variant
                    .payload
                    .map_or(String::new(), |t| format!("({})", rust_type(t)));
                writeln!(source, "V{tag}{payload},").unwrap();
            }
            source.push_str("}\n");
        }
        if matches!(word.origin, crate::checker::Origin::Record(_)) {
            let ty = word.output.unwrap().ty;
            if ty.is_copy() {
                source.push_str("#[derive(Clone,Copy)]\n");
            }
            let fields = word
                .inputs
                .iter()
                .map(|v| rust_type(v.ty))
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(source, "struct {}({fields});", rust_type(ty)).unwrap();
        }
        if word.emitted() {
            emit_word(
                &mut source,
                index,
                words,
                managed,
                checks,
                concurrent,
                tests.and_then(|h| h.results(index)),
            );
        }
    }

    let kind = if let Some(h) = tests {
        h.rust_entry(&mut source, target)
    } else {
        match target {
            Target::Native | Target::Wasi => {
                let main = words
                    .iter()
                    .position(|w| w.name.eq_ignore_ascii_case("main"))
                    .ok_or_else(|| {
                        format!("{} requires a private main ( -- i32 )", target.name())
                    })?;
                let base = if words[main].needs_depth { "0" } else { "" };
                let base = if managed {
                    source.push_str("fn run() -> Result<i32, &'static str> {\n    let initial = initial();\n    let mut state = initial.clone();\n");
                    if checks != TaskChecks::None {
                        writeln!(
                            source,
                            "    tasks::begin_command({:?}); clear_failure();",
                            steps.limit()
                        )
                        .unwrap();
                    }
                    format!("&mut state, {base}")
                } else {
                    base.to_string()
                };
                let mut call = format!("word_{main}({base})");
                if managed {
                    writeln!(source, "    let result = {call}?;\n    state.check_retained(std::iter::empty())?;\n    Ok(result)\n}}").unwrap();
                    call = "run().expect(\"program failed\")".into();
                }
                if output {
                    source.push_str(include_str!("command.rs"));
                    writeln!(source, "\nfn main() {{ publish({call}); }}").unwrap();
                } else {
                    writeln!(source, "\nfn main() {{ println!(\"{{}}\", {call}); }}").unwrap();
                }
                "[[bin]]\nname = \"program\""
            }
            Target::Wasm => {
                if !words.iter().any(|w| w.exported) {
                    return Err("wasm requires at least one exported word".into());
                }
                if owned_exports {
                    component::validate_exports(words)?;
                }
                for (index, word) in words.iter().enumerate().filter(|(_, w)| w.exported) {
                    check_export_name(word.name)?;
                    if component::owned(word) {
                        component::emit(&mut source, index, word, output)?;
                    } else {
                        emit_export(
                            &mut source,
                            index,
                            word,
                            output,
                            managed,
                            concurrent,
                            owned_exports,
                        )?;
                    }
                }
                "[lib]\ncrate-type = [\"cdylib\"]"
            }
        }
    };
    let crates = dependencies.manifest();
    let manifest = format!(
        r#"[workspace]

[package]
name = "program"
version = "0.0.0"
edition = "2024"
publish = false
build = false
autobins = false

{kind}
path = "program.rs"
{crates}"#
    );
    Ok(Package {
        manifest,
        lockfile: dependencies.lockfile().into(),
        source,
    })
}

fn arguments(values: &[Value], base: Option<String>) -> String {
    values
        .iter()
        .map(|v| format!("v{}", v.id))
        .chain(base)
        .collect::<Vec<_>>()
        .join(", ")
}

fn record_ident(name: &str) -> String {
    match name.split_once("::") {
        Some((module, local)) => format!("M{}_{}_{}", module.len(), module, local),
        None => format!("R_{name}"),
    }
}

fn rust_type(ty: Type) -> String {
    match ty {
        Type::Sequence(s) => return record_ident(s.name()),
        Type::Shared(Resource::Sequence(s)) => return format!("&{}", record_ident(s.name())),
        Type::Exclusive(Resource::Sequence(s)) => {
            return format!("&mut {}", record_ident(s.name()));
        }
        Type::Optional(t) => return format!("Option<{}>", rust_type(t.payload())),
        Type::Shared(Resource::Optional(t)) => return format!("&{}", rust_type(Type::Optional(t))),
        Type::Exclusive(Resource::Optional(t)) => {
            return format!("&mut {}", rust_type(Type::Optional(t)));
        }
        Type::Record(r) => return record_ident(r.name()),
        Type::Shared(Resource::Record(r)) => return format!("&{}", record_ident(r.name())),
        Type::Exclusive(Resource::Record(r)) => return format!("&mut {}", record_ident(r.name())),
        Type::Element(_) => unreachable!("interactive handle"),
        Type::Parameter(_) => unreachable!("generic signature cannot reach emission"),
        Type::Sender(t) | Type::Receiver(t) | Type::Sending(t) => {
            return format!("channel::Port<'static, {}>", rust_type(t.ty()));
        }
        Type::Task(t) => return format!("tasks::Job<'static, {}>", rust_type(t.ty())),
        Type::I32 => "i32",
        Type::Cell | Type::BufferCell | Type::Xt(_) => "usize",
        Type::Buffer => "Buffer",
        Type::Shared(Resource::Buffer) => "&Buffer",
        Type::Exclusive(Resource::Buffer) => "&mut Buffer",
        Type::String => "String",
        Type::Image => "image::Image",
        Type::Shared(Resource::Image) => "&image::Image",
        Type::Exclusive(Resource::Image) => "&mut image::Image",
        Type::Shared(Resource::String) => "&String",
        Type::Exclusive(Resource::String) => "&mut String",
        Type::Str => "&'static str",
    }
    .into()
}

fn binding(value: &Value, mutable: &HashSet<usize>) -> String {
    let prefix = if mutable.contains(&value.id) {
        "mut "
    } else {
        ""
    };
    format!("{prefix}v{}: {}", value.id, rust_type(value.ty))
}

fn signature(word: &Word<'_>, mutable: &HashSet<usize>, internal: bool, managed: bool) -> String {
    let ty = word.output.map(|v| rust_type(v.ty));
    let result = if managed {
        format!(
            " -> Result<{}, &'static str>",
            ty.as_deref().unwrap_or("()")
        )
    } else {
        ty.map(|ty| format!(" -> {ty}")).unwrap_or_default()
    };
    let params = (internal && managed)
        .then(|| "state: &mut Store".to_string())
        .into_iter()
        .chain(word.inputs.iter().map(|v| binding(v, mutable)))
        .chain((internal && word.needs_depth).then(|| "base: usize".to_string()))
        .collect::<Vec<_>>()
        .join(", ");
    format!("({params}){result}")
}

fn compare(cmp: Comparison, a: usize, b: &str) -> String {
    let test = match cmp {
        Comparison::Equal => "==",
        Comparison::NotEqual => "!=",
        Comparison::Less => "<",
        Comparison::Greater => ">",
        Comparison::LessEqual => "<=",
        Comparison::GreaterEqual => ">=",
    };
    format!("-i32::from(v{a} {test} {b})")
}

fn unary(op: Unary, a: usize) -> String {
    match op {
        Unary::Offset(n) => format!("v{a}.wrapping_add({n})"),
        Unary::Negate => format!("v{a}.wrapping_neg()"),
        Unary::Abs => format!("v{a}.wrapping_abs()"),
        Unary::Double => format!("v{a} << 1"),
        Unary::Half => format!("v{a} >> 1"),
        Unary::Invert => format!("!v{a}"),
        Unary::Zero(cmp) => compare(cmp, a, "0"),
    }
}

// Managed programs propagate failures through Rust frames so temporary owners
// are dropped before a Wasm export traps. Pure programs keep their original ABI.
fn checked(expression: String, message: &str, managed: bool) -> String {
    if managed {
        format!("{expression}?")
    } else {
        format!("{expression}.expect({message:?})")
    }
}

fn binary(op: Binary, a: usize, b: usize, managed: bool) -> String {
    match op {
        Binary::Subtract => format!("v{a}.wrapping_sub(v{b})"),
        Binary::Min => format!("v{a}.min(v{b})"),
        Binary::Max => format!("v{a}.max(v{b})"),
        Binary::Compare(cmp) => compare(cmp, a, &format!("v{b}")),
        Binary::UnsignedLess => format!("-i32::from((v{a} as u32) < v{b} as u32)"),
        Binary::UnsignedGreater => format!("-i32::from((v{a} as u32) > v{b} as u32)"),
        Binary::And => format!("v{a} & v{b}"),
        Binary::Or => format!("v{a} | v{b}"),
        Binary::Xor => format!("v{a} ^ v{b}"),
        Binary::LeftShift | Binary::RightShift if managed => {
            let (input, method) = if op == Binary::LeftShift {
                (format!("v{a}"), "checked_shl")
            } else {
                (format!("(v{a} as u32)"), "checked_shr")
            };
            format!(
                r#"{input}.{method}(v{b} as u32).ok_or("shift count must be in 0..31")? as i32"#
            )
        }
        Binary::LeftShift => {
            format!(r#"v{a}.checked_shl(v{b} as u32).expect("shift count must be in 0..31")"#)
        }
        Binary::RightShift => format!(
            r#"(v{a} as u32).checked_shr(v{b} as u32).expect("shift count must be in 0..31") as i32"#
        ),
    }
}

fn result_pattern(out: &mut String, results: &[Value], mutable: &HashSet<usize>) {
    if !results.is_empty() {
        out.push_str("let (");
        for result in results {
            if mutable.contains(&result.id) {
                out.push_str("mut ");
            }
            write!(out, "v{},", result.id).unwrap();
        }
        out.push_str(") = ");
    }
}

// Charge nested text on both sides of the boundary. The checker limits
// record layouts, so this expansion is bounded by the number of fields.
fn transfer_size(ty: Type, value: &str, words: &[Word<'_>]) -> String {
    match ty {
        Type::String => format!("{value}.len()"),
        Type::Record(r) => {
            let ctor = words.iter().find(|w| w.path == r.name()).unwrap();
            ctor.inputs
                .iter()
                .enumerate()
                .map(|(i, v)| transfer_size(v.ty, &format!("{value}.{i}"), words))
                .collect::<Vec<_>>()
                .join(" + ")
        }
        Type::I32 => "0".into(),
        _ => unreachable!("checked worker type"),
    }
}

// Tokens cannot cross a word boundary. Preserve first-quotation order and
// compare checked effects, including whether the target returns a value.
fn quoted_targets(word: &Word<'_>, effect: Type) -> impl Iterator<Item = usize> {
    let mut seen = HashSet::new();
    word.instructions.iter().filter_map(move |inst| {
        if let Op::Quote(id) = inst.op
            && inst.outputs[0].ty == effect
            && seen.insert(id)
        {
            Some(id)
        } else {
            None
        }
    })
}

fn variant_name(owner: crate::checker::VariantOwner, tag: usize, words: &[Word<'_>]) -> String {
    match owner {
        crate::checker::VariantOwner::Optional(_) => if tag == 0 { "None" } else { "Some" }.into(),
        _ => format!("{}::V{tag}", rust_type(owner.ty(words))),
    }
}

fn emit_word(
    out: &mut String,
    index: usize,
    words: &[Word<'_>],
    managed: bool,
    checks: TaskChecks,
    concurrent: bool,
    results: Option<&[Value]>,
) {
    let word = &words[index];
    let mutable = word
        .instructions
        .iter()
        .filter(|inst| inst.op == Op::BorrowMut)
        .map(|inst| inst.inputs[0].id)
        .collect();
    writeln!(
        out,
        "\nfn word_{index}{} {{",
        signature(word, &mutable, true, managed)
    )
    .unwrap();
    let mut indent = String::from("    ");
    let groups = charge_groups(word);
    for (inst, weight) in word.instructions.iter().zip(groups) {
        let args = &inst.inputs;
        if checks == TaskChecks::Counted {
            if weight != 0 {
                writeln!(out, "{indent}tasks::charge_steps({weight})?;").unwrap();
            }
        } else if let Some(helper) = checks.helper(inst.op) {
            writeln!(out, "{indent}tasks::{helper}()?;").unwrap();
        }
        if concurrent {
            match inst.op {
                Op::Text(s) => writeln!(out, "{indent}tasks::text({})?;", s.len()).unwrap(),
                Op::MakeString | Op::Clone
                    if args[0].ty != Type::Buffer && args[0].ty != Type::Image =>
                {
                    writeln!(out, "{indent}tasks::text(v{}.len())?;", args[0].id).unwrap()
                }
                Op::Push | Op::Append => {
                    writeln!(out, "{indent}tasks::text(v{}.len())?;", args[1].id).unwrap()
                }
                _ => {}
            }
        }
        let expr = match inst.op {
            Op::Ui(_) => unreachable!("interactive control"),
            Op::Variant { owner, tag } => {
                let variant = variant_name(owner, tag, words);
                let payload = args
                    .first()
                    .map_or(String::new(), |v| format!("(v{})", v.id));
                format!("{variant}{payload}")
            }
            Op::VariantTag { owner, tag } | Op::VariantPayload { owner, tag } => {
                let variant = variant_name(owner, tag, words);
                let has_payload = owner.payload(words, tag).is_some();
                if matches!(inst.op, Op::VariantTag { .. }) {
                    let fields = if has_payload { "(..)" } else { "" };
                    format!("-i32::from(matches!(&v{}, {variant}{fields}))", args[0].id)
                } else if has_payload {
                    format!(
                        "match v{} {{ {variant}(value) => value, _ => unreachable!() }}",
                        args[0].id
                    )
                } else {
                    format!("drop(v{})", args[0].id)
                }
            }
            Op::Pack => format!(
                "{}({})",
                rust_type(inst.outputs[0].ty),
                arguments(args, None)
            ),
            Op::Field { field: Some(i), .. } => format!("v{}.{i}", args[0].id),
            Op::Field { field: None, .. } => {
                let pattern = inst
                    .outputs
                    .iter()
                    .map(|v| {
                        format!(
                            "{}v{}",
                            if mutable.contains(&v.id) { "mut " } else { "" },
                            v.id
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                writeln!(
                    out,
                    "{indent}let {}({pattern}) = v{};",
                    rust_type(args[0].ty),
                    args[0].id
                )
                .unwrap();
                continue;
            }
            Op::Emit | Op::Cr | Op::Print => {
                let write = match inst.op {
                    Op::Emit => format!("emit(v{})", args[0].id),
                    Op::Print => format!("number(v{})", args[0].id),
                    _ => "cr()".into(),
                };
                // Release the borrow before raising a possible Wasm trap.
                checked(
                    format!("OUTPUT.with_borrow_mut(|out| out.{write})"),
                    "program output",
                    managed,
                )
            }
            Op::Begin { test } => {
                let exit = &word.instructions[test];
                let Op::LoopTest { after, .. } = exit.op else {
                    unreachable!()
                };
                let carried = &word.instructions[after - 1].outputs;
                out.push_str(&indent);
                result_pattern(out, &exit.outputs, &mutable);
                out.push_str("{\n");
                indent.push_str("    ");
                // Shadow only the changing values. A nested loop must leave the
                // outer loop's assignment targets in scope once it exits.
                if !carried.is_empty() {
                    write!(out, "{indent}let (").unwrap();
                    for v in carried {
                        write!(out, "mut v{},", v.id).unwrap();
                    }
                    writeln!(out, ") = ({},);", arguments(carried, None)).unwrap();
                }
                writeln!(out, "{indent}loop {{").unwrap();
                indent.push_str("    ");
                continue;
            }
            Op::LoopTest { until, .. } => {
                let cmp = if until { "!=" } else { "==" };
                write!(out, "{indent}if v{} {cmp} 0 {{ break", args[0].id).unwrap();
                if !inst.outputs.is_empty() {
                    write!(out, " ({},)", arguments(&args[1..], None)).unwrap();
                }
                out.push_str("; }\n");
                continue;
            }
            Op::Repeat { .. } => {
                if !args.is_empty() {
                    writeln!(
                        out,
                        "{indent}({},) = ({},);",
                        arguments(&inst.outputs, None),
                        arguments(args, None)
                    )
                    .unwrap();
                }
                indent.truncate(indent.len() - 4);
                writeln!(out, "{indent}}}").unwrap();
                indent.truncate(indent.len() - 4);
                writeln!(out, "{indent}}};").unwrap();
                continue;
            }
            Op::If { otherwise } => {
                // The instruction just before the false arm describes the join.
                let results = &word.instructions[otherwise - 1].outputs;
                out.push_str(&indent);
                result_pattern(out, results, &mutable);
                writeln!(out, "if v{} != 0 {{", args[0].id).unwrap();
                indent.push_str("    ");
                continue;
            }
            Op::Else { .. } | Op::Then => {
                if !args.is_empty() {
                    writeln!(out, "{indent}({},)", arguments(args, None)).unwrap();
                }
                let outer = indent.len() - 4;
                if matches!(inst.op, Op::Else { .. }) {
                    writeln!(out, "{}}} else {{", &indent[..outer]).unwrap();
                } else {
                    indent.truncate(outer);
                    let terminator = if args.is_empty() { "" } else { ";" };
                    writeln!(out, "{indent}}}{terminator}").unwrap();
                }
                continue;
            }
            Op::Binding(binding) => match binding.op {
                Operation::Crc32 => format!("checksum(v{})", args[0].id),
                Operation::Image(op) => match op {
                    ImageOp::Sample => "image::Image::sample()".into(),
                    ImageOp::Grayscale => {
                        format!("{{ let mut img = v{}; img.grayscale(); img }}", args[0].id)
                    }
                    ImageOp::Invert => format!("v{}.invert()", args[0].id),
                    ImageOp::Width => format!("v{}.width()", args[0].id),
                    ImageOp::Height => format!("v{}.height()", args[0].id),
                    ImageOp::Red => checked(
                        format!("v{}.red(v{}, v{})", args[0].id, args[1].id, args[2].id),
                        binding.failure.unwrap(),
                        managed,
                    ),
                },
            },
            Op::Cell(i) | Op::BufferCell(i) => i.to_string(),
            Op::TakeBuffer => format!("state.take(v{})?", args[0].id),
            Op::PutBuffer => format!("state.put(v{}, v{})", args[1].id, args[0].id),
            Op::Fetch => format!("state.cells[v{}]", args[0].id),
            Op::Store => format!("state.cells[v{}] = v{}", args[1].id, args[0].id),
            Op::NewSequence => {
                let Type::Sequence(ty) = inst.outputs[0].ty else {
                    unreachable!()
                };
                format!("state.sequence(v{}, {})?", args[0].id, ty.weight)
            }
            Op::SequenceLen => format!("v{}.items.len() as i32", args[0].id),
            Op::Sequence { method, .. } => {
                use crate::checker::SequenceOp;
                let seq = args[0].id;
                match method {
                    SequenceOp::Capacity => format!("v{seq}.capacity as i32"),
                    SequenceOp::Put => {
                        format!("v{seq}.put(state, v{}, v{})?", args[1].id, args[2].id)
                    }
                    SequenceOp::Has => format!(
                        "-i32::from(v{seq}.find(state, &v{})?.is_some())",
                        args[1].id
                    ),
                    SequenceOp::Find => format!("v{seq}.lookup(state, &v{})?.copied()", args[1].id),
                    SequenceOp::Get => format!("*v{seq}.get(state, &v{})?", args[1].id),
                    SequenceOp::Remove => format!("v{seq}.remove(state, &v{})?", args[1].id),
                    SequenceOp::KeyAt => {
                        let charge = if concurrent {
                            "tasks::text(key.len())?;"
                        } else {
                            ""
                        };
                        format!(
                            "{{ let key = &v{seq}.at(state, v{})?.0; {charge} key.clone() }}",
                            args[1].id
                        )
                    }
                    SequenceOp::Push => format!("v{seq}.push(state, v{})?", args[1].id),
                    SequenceOp::Pop => format!("v{seq}.pop(state)?"),
                    SequenceOp::At => format!("*v{seq}.at(state, v{})?", args[1].id),
                }
            }
            Op::Buffer => format!("state.allocate(v{})?", args[0].id),
            Op::BufferLen => format!("v{}.len()", args[0].id),
            Op::ReadByte => format!("v{}.read(v{})?", args[0].id, args[1].id),
            Op::ByteSpan => format!("state.byte_span({})?", arguments(args, None)),
            Op::CopyBytes => format!("state.copy_range({})?", arguments(args, None)),
            Op::WriteByte => format!(
                "state.write(v{}, v{}, v{})?",
                args[0].id, args[1].id, args[2].id
            ),
            Op::Clone if args[0].ty == Type::Buffer => {
                format!("state.copy_buffer(&v{})?", args[0].id)
            }
            Op::Parameter(_) | Op::Splice(_) => unreachable!("unspecialized parameter"),
            Op::Integer(n) => n.to_string(),
            Op::Text(text) => format!("\"{}\"", text.escape_default()),
            Op::MakeString => format!("String::from(v{})", args[0].id),
            Op::Clone => format!("v{}.clone()", args[0].id),
            Op::Append => format!(
                "{{ let mut s = v{}; s.push_str(v{}); s }}",
                args[0].id, args[1].id
            ),
            Op::ContractStart => continue,
            Op::ReadSlot { borrow: true, .. } | Op::Borrow => format!("&v{}", args[0].id),
            Op::BorrowMut => format!("&mut v{}", args[0].id),
            Op::Push => format!("v{}.push_str(v{})", args[0].id, args[1].id),
            Op::Utf8Bytes => format!("state.copy_utf8(v{})?", args[0].id),
            Op::Utf8Byte => format!(
                "i32::from(*v{}.as_bytes().get(v{} as usize).ok_or(\"UTF-8 byte index out of bounds\")?)",
                args[0].id, args[1].id
            ),
            Op::Utf8Prefix => {
                let charge = if concurrent {
                    "tasks::text(part.len())?;"
                } else {
                    ""
                };
                format!(
                    "{{ let part = v{}.get(..v{} as usize).ok_or(\"invalid UTF-8 prefix length\")?; {charge} part.to_owned() }}",
                    args[0].id, args[1].id
                )
            }
            Op::Len if managed => format!(
                "i32::try_from(v{}.len()).map_err(|_| \"string length exceeds i32\")?",
                args[0].id
            ),
            Op::Len => format!(
                "i32::try_from(v{}.len()).expect(\"string length exceeds i32\")",
                args[0].id
            ),
            Op::Drop if args[0].ty.resource().is_some() => format!("drop(v{})", args[0].id),
            Op::Add => format!("v{}.wrapping_add(v{})", args[0].id, args[1].id),
            Op::Multiply => format!("v{}.wrapping_mul(v{})", args[0].id, args[1].id),
            Op::Unary(op) => unary(op, args[0].id),
            Op::Binary(op) => binary(op, args[0].id, args[1].id, managed),
            Op::Within => {
                let (x, low, high) = (args[0].id, args[1].id, args[2].id);
                format!(
                    "-i32::from((v{x}.wrapping_sub(v{low}) as u32) < v{high}.wrapping_sub(v{low}) as u32)"
                )
            }
            Op::Divide { scaled, result } => {
                let inputs = if scaled {
                    arguments(args, None)
                } else {
                    format!("v{}, 1, v{}", args[0].id, args[1].id)
                };
                let call = checked(format!("divide({inputs})"), "division by zero", managed);
                match result {
                    Division::Remainder => format!("{call}.0"),
                    Division::Quotient => format!("{call}.1"),
                    Division::Both => {
                        let (r, q) = (inst.outputs[0].id, inst.outputs[1].id);
                        writeln!(out, "{indent}let (v{r}, v{q}) = {call};").unwrap();
                        continue;
                    }
                }
            }
            Op::Channel | Op::Send => {
                let input = args.last().unwrap();
                let message = if matches!(input.ty, Type::Task(_)) {
                    format!("channel::Message::Worker(v{})", input.id)
                } else {
                    let bytes = transfer_size(input.ty, &format!("v{}", input.id), words);
                    writeln!(out, "{indent}tasks::transfer({bytes})?;").unwrap();
                    format!("channel::Message::Value(v{})", input.id)
                };
                if inst.op == Op::Channel {
                    writeln!(
                        out,
                        "{indent}let (v{},v{}) = channel::Port::pair({message});",
                        inst.outputs[0].id, inst.outputs[1].id
                    )
                    .unwrap();
                    continue;
                }
                format!("{{ v{0}.send({message})?; v{0} }}", args[0].id)
            }
            Op::Recv => format!("v{}.recv()?", args[0].id),
            Op::Close => format!(
                "v{}.close({})?",
                args[0].id,
                matches!(args[0].ty, Type::Receiver(_))
            ),
            Op::Join if matches!(args[0].ty, Type::Sending(_)) => {
                format!("{{ v{0}.join()?; v{0} }}", args[0].id)
            }
            Op::Spawn => {
                let input = args[0];
                let token = args[1];
                let Type::Task(t) = inst.outputs[0].ty else {
                    unreachable!()
                };
                let bytes = transfer_size(input.ty, &format!("v{}", input.id), words);
                writeln!(out, "{indent}tasks::transfer({bytes})?;").unwrap();
                let mut code = format!(
                    "tasks::start(move || {{ let answer = match v{} {{ ",
                    token.id
                );
                for id in quoted_targets(word, token.ty) {
                    let depth = if words[id].needs_depth { ", 0" } else { "" };
                    write!(
                        code,
                        "{id} => word_{id}(&mut Store::default(), v{}{depth})?, ",
                        input.id
                    )
                    .unwrap();
                }
                let bytes = transfer_size(t.ty(), "answer", words);
                write!(
                    code,
                    "_ => unreachable!() }}; tasks::transfer({bytes})?; Ok(answer) }})?"
                )
                .unwrap();
                code
            }
            Op::Join => format!("v{}.join()?", args[0].id),
            Op::Quote(id) => format!("{id}usize"),
            Op::Call(_) | Op::Execute => {
                let call = |id: usize, inputs: &[Value]| {
                    let base = words[id]
                        .needs_depth
                        .then(|| format!("base + {}", inst.prefix_len));
                    let state = if managed { "state, " } else { "" };
                    let propagate = if concurrent {
                        format!(".inspect_err(|_| record_call({}))?", inst.span.start)
                    } else if managed {
                        "?".into()
                    } else {
                        String::new()
                    };
                    format!("word_{id}({state}{}){propagate}", arguments(inputs, base))
                };
                if let Op::Call(id) = inst.op {
                    call(id, args)
                } else {
                    let (token, inputs) = args.split_last().unwrap();
                    let mut dispatch = format!("match v{} {{ ", token.id);
                    for id in quoted_targets(word, token.ty) {
                        write!(dispatch, "{id} => {}, ", call(id, inputs)).unwrap();
                    }
                    dispatch.push_str("_ => unreachable!() }");
                    dispatch
                }
            }
            Op::Depth if managed => format!(
                "i32::try_from(base + {}).map_err(|_| \"stack depth exceeds i32\")?",
                inst.prefix_len
            ),
            Op::Depth => format!(
                "i32::try_from(base + {}).expect(\"stack depth exceeds i32\")",
                inst.prefix_len
            ),
            Op::Stack(rule) => {
                for &i in rule.discard {
                    if args[i].ty.resource().is_some() {
                        writeln!(out, "{indent}drop(v{});", args[i].id).unwrap();
                    }
                }
                for (&i, value) in rule.copy.iter().zip(&inst.outputs[rule.keep.len()..]) {
                    writeln!(
                        out,
                        "{indent}let {} = v{};",
                        binding(value, &mutable),
                        args[i].id
                    )
                    .unwrap();
                }
                continue;
            }
            Op::ContractCheck { post } => {
                let kind = if post {
                    "postcondition"
                } else {
                    "precondition"
                };
                format!(
                    "if v{} == 0 {{ SITE.set({}); return Err(\"{kind} failed at byte {}\"); }}",
                    args[0].id,
                    inst.span.start + 1,
                    inst.span.start
                )
            }
            Op::ReadSlot { borrow: false, .. } | Op::Dup | Op::PeekReturn => {
                format!("v{}", args[0].id)
            }
            Op::Swap | Op::Drop | Op::ToReturn | Op::FromReturn => continue,
        };
        // When two values remain, only the last one needs a new binding.
        if let Some(value) = inst.outputs.last() {
            writeln!(out, "{indent}let {} = {expr};", binding(value, &mutable)).unwrap();
        } else {
            writeln!(out, "{indent}{expr};").unwrap();
        }
    }
    if let Some(values) = results {
        let slots = arguments(values, None);
        writeln!(out, "    RESULTS.set(vec![{slots}]);").unwrap();
    }
    if managed {
        let result = word.output.map_or("()".into(), |v| format!("v{}", v.id));
        writeln!(out, "    Ok({result})").unwrap();
    } else if let Some(result) = word.output {
        writeln!(out, "    v{}", result.id).unwrap();
    }
    out.push_str("}\n");
}

fn check_export_name(name: &str) -> Result<(), String> {
    // Checked names are unique ASCII words. Only this linker attribute uses
    // their spelling, so even Rust keywords cannot shadow generated functions.
    if name.starts_with("__")
        || matches!(
            name.to_ascii_lowercase().as_str(),
            "memory"
                | "_start"
                | "_initialize"
                | "memcpy"
                | "memset"
                | "memmove"
                | "memcmp"
                | "abort"
                | "malloc"
                | "free"
                | "realloc"
                | "calloc"
                | "rust_eh_personality"
        )
    {
        return Err(format!("reserved WebAssembly export name `{name}`"));
    }
    Ok(())
}

fn emit_export(
    out: &mut String,
    index: usize,
    word: &Word<'_>,
    output: bool,
    managed: bool,
    concurrent: bool,
    owned_exports: bool,
) -> Result<(), String> {
    let name = word.name;
    writeln!(out, "\n#[unsafe(export_name = {name:?})]").unwrap();
    writeln!(
        out,
        "pub extern \"C\" fn export_{index}{} {{",
        signature(word, &HashSet::new(), false, false)
    )
    .unwrap();
    let args = arguments(&word.inputs, word.needs_depth.then(|| "0".into()));
    if owned_exports {
        out.push_str("    exchange::checked(exchange::ready());\n");
    }
    if output {
        out.push_str("    start_output();\n");
    }
    if concurrent {
        out.push_str("    tasks::begin(); clear_failure();\n");
    }
    if managed {
        out.push_str("    let mut state = SAVED.with_borrow(Clone::clone);\n    state.begin();\n");
        writeln!(out, "    let attempt = word_{index}(&mut state, {args});").unwrap();
        out.push_str(
            r#"    let result = match attempt {
        Ok(result) if state.check_retained(std::iter::empty()).is_ok() => {
            SAVED.set(state);
            result
        }
        _ => {
            drop(state);
            std::arch::wasm32::unreachable()
        }
    };
"#,
        );
    } else {
        writeln!(out, "    let result = word_{index}({args});").unwrap();
    }
    if output {
        out.push_str("    finish_output();\n");
    }
    out.push_str("    result\n}\n");
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(all(test, kf_direct_host))]
#[path = "../../tests/bench/cancellation.rs"]
mod cancellation;
