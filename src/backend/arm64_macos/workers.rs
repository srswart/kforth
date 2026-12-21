use super::Assembly;
use super::{address, constant, load, resources::helper, select_target};
use crate::{
    checker::{Instruction, Op, Word},
    syntax::Type,
};

fn message_kind(ty: Type) -> u32 {
    if matches!(ty, Type::Task(_)) {
        2
    } else {
        ty.resource().is_some() as u32
    }
}

pub(super) fn lower(
    out: &mut Assembly,
    inst: &Instruction<'_>,
    word: &Word<'_>,
    id: usize,
) -> bool {
    let a = &inst.inputs;
    let name = match inst.op {
        Op::Spawn => {
            select_target(out, word, a[1]);
            load(out, 1, a[0].id);
            constant(out, 2, message_kind(a[0].ty));
            let Type::Task(result) = inst.outputs[0].ty else {
                unreachable!()
            };
            constant(out, 3, message_kind(result.ty()));
            if !out.x86() {
                out.push_str(" mov x4, x12\n");
            }
            out.label_address(5, "r9", &out.symbol("kf_run_worker"));
            constant(out, 6, inst.span.start as u32);
            "spawn"
        }
        Op::Channel => {
            load(out, 1, a[0].id);
            constant(out, 2, message_kind(a[0].ty));
            address(out, 3, inst.outputs[0].id);
            "channel"
        }
        Op::Send => {
            load(out, 1, a[0].id);
            load(out, 2, a[1].id);
            constant(out, 3, message_kind(a[1].ty));
            "send"
        }
        Op::Recv => {
            load(out, 1, a[0].id);
            "recv"
        }
        Op::Join => {
            load(out, 1, a[0].id);
            constant(out, 2, matches!(a[0].ty, Type::Sending(_)) as u32);
            "join"
        }
        Op::Close => {
            load(out, 1, a[0].id);
            constant(out, 2, matches!(a[0].ty, Type::Receiver(_)) as u32);
            "close"
        }
        _ => return false,
    };
    helper(out, name, inst.span.start, id);
    true
}
