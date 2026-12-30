# Native-direct commands for GNU/Linux

Build a checked knotforth command on a 64-bit Linux machine and copy the resulting ELF executable to another compatible machine. Package a host-specific compiler with the matching runtime archive. Application authors need the system C toolchain and libc development files to link. The deployed command needs the loader and system libraries identified in its release record. The Rust-backed `native` target remains the default and supplies the behavioral reference.

| CLI target | Compiler and executable target | Instruction lowering |
| --- | --- | --- |
| `arm64-linux-direct` | `aarch64-unknown-linux-gnu` | Share the existing AArch64 instruction and frame logic. Supply the Linux calling convention, ELF symbols, sections and relocations. |
| `x86_64-linux-direct` | `x86_64-unknown-linux-gnu` | Implement an x86-64 System V integer and control-flow emitter. Share checked words, runtime operations, portable call semantics and test oracles. |

The initial scope is little-endian, 64-bit, host-native builds on glibc Linux. A request for the other architecture should produce a clear host/target diagnostic and no build path. Cross-compilation, musl, static distribution and 32-bit ARM/x86 would need their own target and qualification decisions. Set the CPU instruction baseline and candidate distro/glibc floor per architecture before packaging. Report the oldest environment in which **both the installed compiler and a copied executable** actually ran.

## What carries across from the Mac

| Existing implementation | Linux work and acceptance boundary |
| --- | --- |
| The frontend supplies a checked module, linked word IDs, source spans and specialized words. The ARM emitter selects contracts and follows both calls and quotations. | Share reachable-word selection, typed layouts, literal metadata and test dictionaries where they agree. Keep staged words, compiler recipes, borrow checking and diagnostics in the existing frontend. Compare the Mac fixtures before and after each extraction. [Current emitter](../../src/backend/arm64_macos/mod.rs) |
| A private word receives the context pointer, input-cell pointer, output-cell pointer and caller depth. Status travels through the machine return register. Resources use checked handles. | Preserve 32-bit cells and pointer-width addresses. Test status and result independently with a C caller and a result-slot sentinel. Verify call alignment, callee-saved registers and the C layout of descriptors, callbacks and probe tables on each architecture. [Frame code](../../src/backend/arm64_macos/frame.rs) · [C runtime interface](../../src/backend/arm64_macos/runtime.h) |
| AArch64 instructions in the Mac emitter contain Darwin-specific symbol names, section directives and address materialization. | Isolate those choices at emission sites. Exercise a link containing code, literal data, a table of function pointers, an indirect call and an external helper. For x86-64, use its own register and frame rules, RIP-relative addressing and signed arithmetic lowering. Include divide overflow, zero divisors and shifts outside the valid range. [Arm calling convention](https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst) · [x86-64 System V ABI](https://gitlab.com/x86-psABIs/x86-64-ABI) |
| The resource archive, command/probe C hosts and runtime implement ownership, storage transactions, metering, output and worker callbacks. The compiler build originally embedded an archive only for Apple Silicon. | Build the shared runtime for the compiler's exact target triple. Check its ABI version at link time and record archive identity at packaging. Use the system C compiler driver and linker with an argument vector and a private staging directory. Link a position-independent executable with the host CRT and allowed system libraries. Preserve the Mac runtime ABI and publication controls. [Archive build](../../build.rs) · [Current driver](../../src/driver/build/arm64_macos.rs) |
| Public project, locked-bundle, contract, law, task and scorer fixtures already carry independent expected results. The portable-word audit distinguishes frontend expansion from executed backend instructions. | Drive the same fixtures through file, library, project and locked-bundle inputs on both Linux hosts. Parameterize host-specific adapters and inspection. Exercise zero/two worker permits, actual overlap, rollback and wrong-output controls. Browser-only UI words keep their host diagnostic. The scorer export adapter is a test host. [Vocabulary matrix](../evaluations/arm64-vocabulary.md) · [Scorer oracles](../evaluations/arm64-resources.md) |

## Delivery sequence

| Phase | Exit evidence |
| --- | --- |
| 1. Shared native ABI and ELF linking | A C caller runs a small assembly word on each Linux architecture. The object identifies the expected machine, the result slot holds 49, status is zero and the Mac regression gate passes. |
| 2. Integer commands | An explicit build on each matching host produces a relocatable-in-the-filesystem ELF command. Copied artifacts match exact command output, exit behavior and failure oracles. File, library, project and verified-bundle builds pass. |
| 3. Runtime and portable vocabulary | Both architectures pass owned-resource, scorer, contracts/laws, worker and complete portable inventory checks. A wrong quotation, changed reply byte and wrong worker result each fail the intended oracle. |
| 4. Installation and release | Independently qualify each architecture's offline kit on the declared Linux floor. Publish defensive review findings, interrupted/concurrent build results and within-host performance distributions against Rust-native. Record an opt-in release or deferral for each target. |

Capture the host architecture, actual CPU or emulator, distribution, kernel, glibc, compiler/linker and source revision in every gate report. Emulated execution is useful for early checks. Use matching-architecture hardware for release and performance evidence. A container can exercise an older userspace while still using the host kernel. Record those observations separately.

## Acceptance command

The [command smoke test](../../tests/linux_direct/commands.py) exists now. It builds, copies and runs five public fixtures, checking both output streams, exit status and the reason for a language failure. For the Linux targets it also checks the ELF class, byte order and machine. From the checkout root:

```sh
cargo build --locked
python3 tests/linux_direct/commands.py native
```

Run the matching line on each Linux host. A missing target or wrong-architecture executable must fail this gate.

```sh
python3 tests/linux_direct/commands.py arm64-linux-direct
python3 tests/linux_direct/commands.py x86_64-linux-direct
```

At planning time all five cases passed on Rust-native and on the existing Apple Silicon direct target on macOS 27.3. A command returning 48 in place of 49 failed the smoke test despite its successful exit. The baseline CLI rejected both names. Both now build on the matching GNU/Linux host. The [release and measurement record](../evaluations/linux-native-direct.md) distinguishes native ARM64 qualification from emulated x86-64 coverage. The [roadmap](../roadmap.md#proposed-linux-native-direct-targets) links the implementation records. Start with the [result-slot exercise](../learning/linux-native-direct.md).
