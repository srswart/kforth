//! Private entry for up to two i32 arguments and a single i32 result.
//! The public adapter publishes the result only after a successful status.
use super::{Assembly, Frame, address, constant, load, select_target, store};
use crate::{
    checker::{Instruction, Op, Word},
    syntax::Type,
};
use std::fmt::Write;

pub fn eligible(word: &Word<'_>) -> bool {
    word.inputs.len() <= 2
        && word.inputs.iter().all(|v| v.ty == Type::I32)
        && word.output.is_some_and(|v| v.ty == Type::I32)
}

pub fn adapter(out: &mut Assembly, id: usize, arity: usize) {
    out.isa(
        " stp x29,x30,[sp,#-32]!\n mov x29,sp\n str x2,[sp,#16]\n",
        " push rdx\n",
    );
    for i in 0..arity {
        super::frame::access(out, "ldr", 4 + i as u8, "x1", i);
    }
    if out.x86() {
        writeln!(
            out,
            " call Lscalar{id}\n pop rcx\n test eax,eax\n jnz 1f\n mov [rcx],edx\n1:\n ret"
        )
        .unwrap();
    } else {
        writeln!(out," bl Lscalar{id}\n cbnz w0,1f\n ldr x2,[sp,#16]\n str w1,[x2]\n1:\n ldp x29,x30,[sp],#32\n ret").unwrap();
    }
    writeln!(out, "Lscalar{id}:").unwrap();
}

pub fn emit(
    out: &mut Assembly,
    word: &Word<'_>,
    id: usize,
    inst: &Instruction<'_>,
    frame: &Frame,
    targets: &[bool],
) {
    let direct = match inst.op {
        Op::Call(target) => Some(target),
        _ => None,
    };
    let args = if direct.is_none() {
        let (token, args) = inst.inputs.split_last().unwrap();
        select_target(out, word, *token);
        args
    } else {
        &inst.inputs
    };
    let fast = direct.is_some_and(|target| targets[target]);
    let result = inst.outputs.first().map_or(frame.scratch, |v| v.id);
    let register_result = out.allocation.reg(result).is_some();
    if fast {
        for (i, arg) in args.iter().enumerate() {
            load(out, 4 + i as u8, arg.id);
        }
    } else {
        for (i, arg) in args.iter().enumerate() {
            load(out, 9, arg.id);
            store(out, 9, frame.scratch + i);
        }
        address(out, 1, frame.scratch);
        address(
            out,
            2,
            if register_result {
                frame.scratch
            } else {
                result
            },
        );
    }
    out.context();
    constant(out, 3, inst.prefix_len as u32);
    out.isa(
        " ldur w9, [x29, #-20]\n add w3, w3, w9\n",
        " add ecx,[rbp-20]\n",
    );
    if let Some(target) = direct {
        let op = if out.x86() { "call" } else { "bl" };
        let entry = if fast { "Lscalar" } else { "Lword" };
        writeln!(out, " {op} {entry}{target}").unwrap();
    } else {
        out.isa(" blr x12\n", " call r8\n");
    }
    out.isa(" cbz w0, 1f\n", " test eax,eax\n jz 1f\n");
    out.context();
    constant(out, 1, inst.span.start as u32);
    out.call("kf_record_call");
    out.jump(&format!("Lreturn{id}"));
    out.push_str("1:\n");
    if fast {
        store(out, if out.x86() { 2 } else { 1 }, result);
    } else if register_result {
        load(out, 9, frame.scratch);
        store(out, 9, result);
    }
}
