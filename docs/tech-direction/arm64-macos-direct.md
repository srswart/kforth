# Direct ARM64 compilation for macOS

**Implemented command and test target.** On Apple Silicon, `kforth build FILE --target arm64-macos-direct` lowers checked words to ARM64 assembly and links a standalone Mach-O command using the local Apple SDK. File, library, project and locked-bundle builds use the usual frontend. The [integer exercise](../learning/arm64-integer.md) runs against the checkout.

Stages 1 and 2 support integer words, control flow, staged definitions, UTF-8 output, cells, owned strings and buffers, checked byte access and compiled assertions and laws over this vocabulary. The development compiler embeds a versioned runtime archive. Apple clang links the generated assembly, C entry shim and archive. The driver targets macOS 13.0. Execution has been verified on macOS 27.3. The Rust-backed `native` command remains the reference. [Resource exercise](../learning/arm64-resources.md) · [Exact-reply qualification](../evaluations/arm64-resources.md)

Stage 3 adds records, ordered collections, checked indirect calls, portable bindings, contract sites and native worker transfers. The [parity report](../evaluations/arm64-parity.md) records the tested host policies and reproducible controls.

Stage 4 qualifies the offline Apple Silicon kit on macOS 27.3. A staged install can link and run a buffer command before replacing the previous compiler. A failed link preserves the last successful executable. Rust-backed native remains the default. The release record includes installation and interruption controls, six measured target/workload pairs and the outstanding macOS 13 device check. [Delivery report](../evaluations/arm64-delivery.md)

## Reuse boundary

The natural handoff is `CheckedModule`. Within each word, an instruction already records its operation, typed input and output value IDs, source span and local stack prefix. A call names an index in the linked dictionary. This is enough to implement a second emitter without parsing Forth again or discovering its stack effects a second time. [Checked representation](../../src/checker/mod.rs) · [Direct Wasm lowering](../../src/backend/direct.rs)

| Existing logic | ARM64 implementation |
| --- | --- |
| Checking, specialization, linked call IDs, contract selection | Consume the same checked module and selected contract mode. Preserve linked IDs when filtering words. Share a pure walk of dependencies when both emitters need the same answer. |
| Stack shuffles, branches and return-stack values | Use the checked IDs to plan moves and branch joins. Wasm locals, structured blocks and helper function indices belong to the Wasm emitter. The ARM emitter assigns frame slots, labels and calls. |
| Arithmetic and storage rules | Reuse Rust runtime operations behind a small C-compatible interface where possible. Inline simple integers; compare both paths against the current native target. |
| Storage transactions and work accounting | Reuse limits and runtime checks. If both targets later need the same analysis of possible writes, extract the existing call-graph analysis. A native command can start with one draft state for the entire invocation. |
| Component export wrappers | The command starts at a private `main ( -- i32 )`. A bowling program can test its scorer logic directly. Its WIT exports, canonical allocator and HTTP host belong to its component packaging. |

The `DirectArm64Macos` driver variant uses the [ARM64 emitter](../../src/backend/arm64_macos/mod.rs) to turn reachable checked words into assembly or a diagnostic. The driver owns tool invocation and artifact publication. Extract shared decisions incrementally. A broad rewrite of the working Wasm emitter would add risk before a second target has demonstrated a need for it. [Build dispatch](../../src/driver/build/mod.rs) · [Command entry selection](../../src/backend/mod.rs)

### Compile-time expansion and runtime dispatch

Defining words (`define:`, `make`, `param`), staged expressions in brackets, captured quotations with `splice`, compiler recipes (`compiler:`, `literal`, `postpone`) and generic specialization all use the existing frontend. ARM64 support for a generated word depends on the operations and types in its expanded body. For example, the following program should work at the integer-command stage. [Compile-time semantics](compile-time-programming.md) · [Generic specialization](../../src/checker/generic.rs)

```forth
define: adder ( i32 -- i32 ) param + ;
[ 6 7 * ] make adder add-answer
: main ( -- i32 ) 1 add-answer ;
```

The frontend computes 42 and substitutes it for `param`. The emitter receives a word that adds 42 to its argument. Its native caller should observe 43. For a spliced quotation, retain the linked private helper and emit the call at the splice site. For a generic, preserve the concrete types of each specialization so its native move and cleanup behavior matches those types. [Staged fixture](../../tests/fixtures/staged.kf) · [Quotation fixture](../../tests/fixtures/quotation.kf)

A recipe can also emit a runtime operation. For example, `postpone execute` adds an `execute` to the checked body. The emitter compares the token ID against the word’s quotations with the required checked effect. It calls the matching code address and forwards the hidden caller depth. The existing recipe fixture exercises this distinction. [Recipe fixture](../../tests/fixtures/recipe.kf) · [Runtime dispatch fixture](../../tests/fixtures/direct-tokens.kf)

## From a checked word to machine code

For `( i32 i32 -- i32 ) + dup *`, the checker identifies two input values, their sum, a duplicate of the sum, and the product. A leaf can add two 32-bit registers and multiply the sum by itself. A temporary emitter exercised this path on Apple Silicon: a C caller observed 49 for `(3,4)` and 9 for `(-2,5)`. That experiment covered three operations and a leaf call.

Start the general emitter with **one home slot per live checked value**, using scratch registers for each instruction. A value ID is local to a word. Mapping each ID permanently to a same-numbered CPU register would break on a sufficiently long word or across a call. Reserve incoming parameters, result space, outgoing arguments and spill slots in the frame plan. Round frames to 16 bytes, preserve the frame pointer and link register in non-leaf calls, and leave Apple’s reserved `x18` alone. Use numeric internal symbol IDs so module paths and punctuation in word names never become assembler syntax. [Apple ARM64 calling convention](https://developer.apple.com/documentation/xcode/writing-arm64-code-for-apple-platforms)

Lower a branch to labels and conditional branches. At each join or loop back-edge, move values into the entry slots expected by the checker. Schedule those moves as parallel assignments, using a temporary slot to break cycles. Carry the hidden caller depth through words that query `depth`. Keep the knotforth return stack distinct from the machine call stack. Cover a nested call with values live across it, a loop that swaps two values, and a call with a nonempty stack prefix before attempting register allocation. [Depth fixture](../../tests/fixtures/direct-depth.kf) · [Branch fixture](../../tests/fixtures/direct-branches.kf)

Use 32-bit arithmetic for wrapping add and multiply. Produce knotforth true as `-1`. Check shift counts and a zero divisor before executing their machine operations. For scaled division, widen operands before multiplication and narrow only the final results. Compare quotient and remainder order, signs, and the `i32::MIN / -1` boundary with the existing helper. [Division contract in code](../../src/runtime/division.rs)

## Word calls, runtime ownership and failures

For the first implementation, use this **private, versioned call convention** for generated words. A uniform signature makes spills, wide knotforth signatures and failure paths testable before optimizing calls.

```c
int32_t kf_word_N(struct kf_context *ctx, const uint32_t *args,
                  uint32_t *result, uint32_t caller_depth);
```

The four arguments occupy `x0`, `x1`, `x2` and `w3` at entry. On return, `w0 == 0` means success. The caller owns the argument and result slot areas. A void word leaves the result untouched. Use 32-bit slots for integer bits and for opaque context-owned resource IDs. Native pointers cross this interface only in pointer-width fields. Keep Rust container layouts private. A record occupies one owner slot. Packing moves the fields in declaration order into a runtime-owned tree. Projection moves the selected field out and releases the remaining fields when the source is consumed. A shared projection copies the selected copyable field. Destructuring moves fields out in declaration order before releasing the empty record. A consuming single-field projection replaces that field with an empty scalar, then drops the remaining fields in declaration order through the Rust vector. On failure the context drops each remaining owner, including its subtree.

The development compiler packages `libkf_resource_v2.a` for `aarch64-apple-darwin`. Generated code passes handle IDs to versioned functions such as `kf_span_v1`, which resolves two buffer loans and calls `Store::byte_span`. A helper returns a zero-extended 32-bit result on success and a negative 64-bit sentinel on failure. The command shim records the failure reason and source byte. Moving an owner transfers its handle. Cloning allocates an independent copy. On exit the context disposes of remaining owners. [Runtime ABI](../../crates/kforth-arm64-runtime/src/lib.rs) · [Meter boundary fixture](../../tests/fixtures/byte-span.kf)

**Shared and exclusive loans.** The common checker enforces knotforth’s ownership rules on source and generated words. Shared loans (`&`) can coexist. An exclusive loan (`&mut`) requires exclusive access, including when another loan is saved on the return stack. Preserve the checker’s diagnostic and source spans on rejection. In valid code, a native loan refers to the same live owner for the duration of the checked use. Ending a loan leaves that owner alive. A move transfers the cleanup obligation exactly once. At a branch join or early failure, release only owners still live on that path. [Loan checker](../../src/checker/loans.rs) · [Valid shared reads followed by mutation](../../tests/fixtures/borrowed.kf)

For example, `: size ( Buffer -- i32 ) & len nip ;` borrows the buffer to read its length, ends the loan, then drops the owner. The sequence `4 buffer & >r &mut` attempts an exclusive loan while the shared loan is still on the return stack. The checker must reject it before native frame layout begins. The same rule applies inside generic specializations. [Borrowed-owner rejection](../../tests/fixtures/loan-error.kf) · [Invalid generic duplication](../../tests/fixtures/bad-generic.kf)

A command-entry shim calls the generated private `main`. A successful command with empty output prints the signed result and a newline on stdout. When the program emitted text, write those exact bytes on stdout and the result line on stderr. Exit successfully in both cases. On a language failure, discard pending output and state, report the diagnostic on stderr and exit nonzero. Charge the same resource budgets as the corresponding native mode; the interpreter, task-enabled code and ordinary scalar commands have different metering contexts. The test harness must distinguish a knotforth trap from a process crash. [Command output](../../src/backend/command.rs) · [Test observations](../../src/driver/test.rs)

## Producing and installing the Mach-O executable

1. Reuse existing file, project and locked-bundle loading. Validate the private entry and supported operations before starting the toolchain. Name the offending word, operation and source location for an unsupported feature.
2. Emit a `.s` file and the program’s entry descriptor in a staging directory. Use position-independent code, local labels for branches, and Mach-O symbol spelling for external functions. Put immutable literals in read-only sections. Let Apple’s toolchain handle relocations, load commands and final executable layout.
3. Resolve the compiler and SDK via `xcrun --sdk macosx`. Invoke the compiler driver with an argument vector, fixed architecture and an explicit deployment minimum. The [driver](../../src/driver/build/arm64_macos.rs) links `words.s`, the selected C entry, shared context code and `libkf_resource_v2.a` with dead stripping. Use the same deployment minimum for the runtime. macOS 13 is a candidate floor and needs an actual run on that version before publication. [Apple command-line tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools)
4. For the local release, embed the matching archive in the installed compiler at packaging time and materialize it for linking. This keeps the existing single-file CLI install workflow. Build it once per runtime/architecture version. Check the compiler size increase and license contents before adopting this layout. Application builds use the local SDK and linker offline. [Current installer](../../install.py)
5. Hold the existing per-input/target build lock through linking. Publish by same-filesystem rename only on success and print the absolute executable path. A failed rebuild returns an error and never reports an older executable as the result. Inspect `file`, `otool -hv`, `otool -l` and `otool -L` for ARM64, `MH_EXECUTE`, deployment version and system-only dynamic dependencies. Verify the local linker signature with `codesign --verify`. Separate release signing and notarization decisions from the local-build gate.

## Runnable Mach-O boundary check

Run this on an Apple Silicon Mac with the Command Line Tools or Xcode. It exercises the proposed status/result convention with hand-written assembly and a C caller. This isolates the platform boundary from the language emitter. It complements the earlier checked-word probe.

```sh
(
  set -eu
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  cd "$work"
  cat >word.s <<'ASM'
.text
.p2align 2
.globl _kf_word_0
_kf_word_0:
    ldp w4, w5, [x1]
    add w4, w4, w5
    mul w4, w4, w4
    str w4, [x2]
    mov w0, #0
    ret
ASM
  cat >caller.c <<'C'
#include <stdint.h>
#include <stdio.h>
struct kf_context;
extern int32_t kf_word_0(struct kf_context *, const uint32_t *, uint32_t *, uint32_t);
int main(void) {
    const uint32_t args[] = {3, 4};
    uint32_t result = 0;
    if (kf_word_0(NULL, args, &result, 0) || result != 49) return 1;
    printf("%u\n", (unsigned)result);
    return 0;
}
C
  xcrun --sdk macosx clang -arch arm64 -mmacosx-version-min=13.0 word.s caller.c -o program
  file program
  otool -hv program
  otool -L program
  codesign --verify program
  env -i PATH=/usr/bin:/bin ./program
)
```

Verified on macOS 27.3 with SDK 27.3: `file` reported an arm64 Mach-O executable, `otool` reported `EXECUTE` and only the system `libSystem.B.dylib` dependency, signature verification succeeded, and stdout was `49`. Predict what the C caller sees if the emitter returns 49 in `w0` and omits the store through `x2`. In the negative control, the caller interpreted 49 as failure and exited 1. A test that only inspects the disassembly would miss the calling-convention error.

The [ARM64 delivery plan](../roadmap.md#proposed-apple-silicon-command-target) links the component and planned advances for each gate.

## Delivery and acceptance

| Stage | Scope | Gate before widening support |
| --- | --- | --- |
| 1. Integer command | Target dispatch, local Apple toolchain, integer words, private main, calls, stack moves, branches, loops, checked arithmetic, entry and output | Compare result, exit status, stdout and stderr with `--target native`. Require the staged and spliced-quotation fixtures to print 43 and 42 respectively. Exercise high register pressure, nested calls, loop joins, signed boundaries, rejected operations, a missing SDK and a failed rebuild. Copy only the executable to a clean directory and run it. |
| 2. Resources and scorer | Runtime archive, cells, owned Buffer/String, checked byte access, `bspan`, output staging, error cleanup, native test-probe protocol | Require the borrowed-String fixture to print 10 and the loan-error fixtures to fail with the existing checker diagnostics before assembly. Exercise owner cleanup on a failing path. Run the byte-span assertions and seeded scorer body tests against both native targets. A host-side scorer fixture must supply owned input and compare exact result bytes and status, including a full 1 MiB padded game. The native test adapter supplies that entry; the downstream HTTP service continues to use WIT. |
| 3. Broader parity | Records, collections, execution tokens, bindings, instrumented contracts, assertions/laws, tasks and channels | Publish a fixture-by-feature matrix against Rust-backed native, covering the union of portable words supported by the two Wasm routes. Record the expected behavior wherever the routes differ. Include the compiler recipe that emits `execute`, typed dispatch with caller depth, and generic record owners. For tasks, test value ordering, limits, cleanup and actual worker overlap before claiming threaded parity. Exercise repeated failures and verify source diagnostics. |
| 4. Distribution and performance | Runtime/CLI upgrade pairing, oldest supported OS, clean-machine execution and measurements | Verify installed builds without Cargo, inspect dependencies and signature, test concurrent rebuilds and mismatched runtime versions. Record cold/warm build time, startup, throughput, binary size and memory for identical workloads. Include the compiler/runtime distribution size. |

Stage 1 smoke test with a CLI built from this checkout:

```sh
exe=$(kforth build examples/math.kf --target arm64-macos-direct) &&
  file "$exe" && "$exe"       # arm64 Mach-O, then 49
```

Use the existing [host comparison suite](../../tests/hosts.py) and [bowling measurements](../evaluations/direct-owned-exports.md) as starting points. A deliberately wrong flag value, a result sent to the wrong stream, and a scan that omits the nonmember charge should each fail a named test. Run the macOS gates on Apple Silicon; keep the existing Wasm host tests green as shared analyses move.

**Planning estimate for one engineer familiar with knotforth:** 1–2 weeks for Stage 1, 4–8 weeks cumulative for the scorer milestone, and roughly 3–6 months cumulative for broad parity and qualification. These are estimates. Owning a Mach-O writer or bundling a linker would be a separate project. Reassess the schedule after a nested-call build and the first resource-cleanup test; those cover the two largest gaps in the leaf prototype.
