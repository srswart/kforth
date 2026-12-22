//! Host ISA and object-file conventions used by the checked native word lowering.
use std::fmt::{self, Write};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NativeMachine {
    MacArm64,
    LinuxArm64,
    LinuxX86_64,
}

impl NativeMachine {
    #[cfg(all(test, kf_direct_host))]
    pub(super) fn test_host() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacArm64
        } else if cfg!(target_arch = "aarch64") {
            Self::LinuxArm64
        } else {
            Self::LinuxX86_64
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::MacArm64 => "arm64-macos-direct",
            Self::LinuxArm64 => "arm64-linux-direct",
            Self::LinuxX86_64 => "x86_64-linux-direct",
        }
    }
}

pub(super) struct Assembly {
    pub machine: NativeMachine,
    pub scalar_calls: bool,
    pub fuse_branches: bool,
    pub allocation: super::allocation::Allocation,
    pub text: String,
}

impl Write for Assembly {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.text.push_str(text);
        Ok(())
    }
}

impl Assembly {
    pub fn new(machine: NativeMachine) -> Self {
        let mut asm = Self {
            machine,
            allocation: Default::default(),
            scalar_calls: true,
            fuse_branches: true,
            text: String::from(".text\n.p2align 2\n"),
        };
        if asm.x86() {
            asm.push_str(".intel_syntax noprefix\n");
        }
        asm
    }
    pub fn x86(&self) -> bool {
        self.machine == NativeMachine::LinuxX86_64
    }
    pub fn push_str(&mut self, line: &str) {
        self.text.push_str(line);
    }
    pub fn isa(&mut self, arm: &str, x86: &str) {
        self.push_str(if self.x86() { x86 } else { arm });
    }
    pub fn symbol(&self, name: &str) -> String {
        if self.machine == NativeMachine::MacArm64 {
            format!("_{name}")
        } else {
            name.to_owned()
        }
    }
    pub fn global(&mut self, name: &str) {
        let sym = self.symbol(name);
        writeln!(self, ".globl {sym}\n{sym}:").unwrap();
    }
    pub fn data(&mut self, pointers: bool) {
        self.push_str(match (self.machine, pointers) {
            (NativeMachine::MacArm64, true) => ".section __DATA_CONST,__const\n",
            (NativeMachine::MacArm64, false) => ".section __TEXT,__const\n",
            (_, true) => ".section .data.rel.ro,\"aw\"\n",
            (_, false) => ".section .rodata\n",
        });
    }
    pub fn label_address(&mut self, arm: u8, x86: &str, label: &str) {
        match self.machine {
            NativeMachine::MacArm64 => writeln!(
                self,
                " adrp x{arm}, {label}@PAGE\n add x{arm}, x{arm}, {label}@PAGEOFF"
            ),
            NativeMachine::LinuxArm64 => writeln!(
                self,
                " adrp x{arm}, {label}\n add x{arm}, x{arm}, :lo12:{label}"
            ),
            NativeMachine::LinuxX86_64 => writeln!(self, " lea {x86}, [rip + {label}]"),
        }
        .unwrap();
    }
    pub fn context(&mut self) {
        self.isa(" ldur x0, [x29, #-16]\n", " mov rdi, [rbp-16]\n");
    }
    pub fn call(&mut self, name: &str) {
        let op = if self.x86() { "call" } else { "bl" };
        let sym = self.symbol(name);
        writeln!(self, " {op} {sym}").unwrap();
    }
    pub fn jump(&mut self, label: &str) {
        let op = if self.x86() { "jmp" } else { "b" };
        writeln!(self, " {op} {label}").unwrap();
    }
    pub fn finish(mut self) -> String {
        if self.machine != NativeMachine::MacArm64 {
            self.push_str(".section .note.GNU-stack,\"\",%progbits\n");
        }
        self.text
    }
}
