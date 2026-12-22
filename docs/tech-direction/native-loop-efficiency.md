# Closing the native loop performance gaps

The level-one compiler now specializes signed division in Mandelbrot, removes scratch-memory transfers in GCD and reuses compatible loop registers in xorshift. All three kernels meet the ARM64 threshold against Rust. The next phase investigates Buffer costs in sieve. The baseline is master at `5b924b3`. [Measured phase results](../evaluations/native-loop-efficiency.md) · [Previous release decisions](../evaluations/native-optimization.md)

## What the diagnosis established

Five measured runs per variant followed a warmup on one Apple Silicon Mac. All variants produced the frozen checksum. Timings are median milliseconds and comparisons use the same source and host. The experiments edited specific generated programs. The compiler work must prove eligibility from checked values and handle arbitrary inputs. [Raw samples and input hashes](../../arrive/evidence/native-loop-diagnosis/timings.json) · [Diagnostic edits to generated code](../../arrive/evidence/native-loop-diagnosis/experiments.diff)

| Workload | Direct / Rust | Experiment | Decision |
| --- | --- | --- | --- |
| Mandelbrot | 581 / 192 | Widened products followed by shifts, with a signed correction where needed, took 326. | Implement positive power-of-two quotient lowering first on both AArch64 native targets. |
| GCD | 473 / 231 | A register temporary for loop transfers took 388. Both backends still performed division. | Schedule simultaneous copies by their physical locations. |
| Xorshift | 182 / 136 | Keeping loop values in the same registers took 137. The control-flow-only edit took 183. | Prefer the same register for compatible loop values. Shift fusion and unrolling alone produced little change in separate trials. |
| Sieve | 465 / 156 | Clear, mark and tally took 112, 239 and 102 in direct code versus 41, 90 and 23 in Rust. | Investigate marking first. Both builds call a write routine. The timings alone cannot distinguish helper overhead, owner lookup, bounds checks or the cost of making a shared Buffer writable. |

The table uses the original paired series for each question. In the timing file, Mandelbrot and GCD come from `observations`, xorshift from `split`, and sieve from `additional`. Sieve phase times come from timed builds; its whole-command comparison uses ordinary builds.

## Implementation sequence

| Phase | Advance | Deliverable and decision |
| --- | --- | --- |
| Native arithmetic and loop transfers | [ADV-ARM64-017](../../arrive/systems/081-freecast-core/advances/ADV-ARM64-017.md) | Lower eligible signed quotients by a proven positive power of two. Preserve the widened product, rounding toward zero and final i32 narrowing. Retain ordinary lowering for dynamic or nonpositive divisors, remainders and two-result division. |
| | [ADV-BACKEND-027](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-027.md) | Emit register transfers for eligible scalar parallel copies, including cycles. Keep staging for unsupported, mixed or spilled transfers until independently proven safe. |
| | [ADV-BACKEND-028](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-028.md) | Prefer compatible physical homes for loop inputs and results. Admit reuse only after checking every incoming edge and the instruction's read/write order. |
| | [ADV-HOSTS-026](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-026.md) | Run the arithmetic and loop quality gate. Compare each change against the previous compiler and the frozen baseline. Publish remaining causes or uncertainties. |
| Native Buffer costs and release qualification | [ADV-HOSTS-027](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-027.md) | Build a reproducible sieve phase timer. Vary one cost at a time, including owner resolution and unique/shared writes. Select a candidate only if it explains a repeatable whole-command gain. |
| | [ADV-RUNTIME-016](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-016.md) | Implement the smallest supported Buffer specialization justified by that experiment, or record a measured deferral. Verify fail order, copy-on-write, work accounting and rollback. |
| | [ADV-HOSTS-028](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-028.md) | Repeat the end-to-end release checks and decide per target. Keep level one opt-in anywhere performance, host qualification or correctness remains open. |

### Correctness controls

- Compare both compiled levels to the interpreter or Rust reference. For example, `-7 3 4 */` yields −5. An arithmetic shift of the product alone yields −6. Prove a nonnegative product before omitting the correction for a square. Use `src/runtime/division.rs` for the oracle and cover extrema, including results that narrow to i32.
- In a two-register swap, both old values must survive until consumed. Exercise a three-cycle, fan-out, identity moves, pressure spills and nested loop exits. A saved return-stack value read on the next trip remains live even after its final textual use. Check full-width callee-saved registers on success and trap exits using the independent C caller.
- For Buffer writes, check the index before validating the byte. The first write to shared storage may charge for a copy and fail. Compare unique and shared storage, snapshots, empty and end-of-buffer inputs, first fault and state after rollback. Keep a resolved address only for a lifetime the compiler or runtime can prove, accounting for moves, aliases and calls. A positive checksum from sieve cannot establish these properties.

### First arithmetic exercise

Save this as `quarters.kf` and run `kforth test quarters.kf --target arm64-macos-direct --opt=1`. The current compiler passed both checks at levels zero and one. Change the first expected result to −6 (ASCII `-6` in the source) to reproduce the wrong-rounding control. It failed with `expected [-6], actual [-5]`. The specialization must preserve these answers when the generated instructions change.

```forth
: quarters ( i32 -- i32 ) 3 4 */ ;
test: signed-products
  T{ -7 quarters -> -5 }T
  T{ 7 quarters -> 5 }T ;
```

### Measuring progress

Build the baseline and candidate release compilers separately. Use the same host, sources, toolchain, command policy and worker settings. Warm up each artifact, rotate baseline, candidate and Rust order, and collect at least five measured samples per variant. Archive hashes, per-run timings and checksums, medians and spread. Repeat ambiguous measurements. Inspect the executed loop in the emitted code. Compare each isolated change before combining them.

The production goal is the existing **≤2.50 direct/Rust time on each native kernel**. At baseline Mandelbrot and sieve missed it on both ARM64 hosts. After the loop phase sieve still misses it on both. GCD and xorshift already pass, so their advances also need a repeatable improvement over the previous level-one compiler on their named workload. For Buffer specialization require both a repeatable sieve improvement and exact behavioral parity. A missed target stays visible even when an individual improvement ships. Prototype milliseconds are evidence for prioritization.

Run the existing public controls from a matching native host. Substitute the Linux target on GNU/Linux. The kernel command writes its evidence and exits nonzero on a missed release threshold.

```sh
cargo build --release --locked
export KFORTH="$PWD/target/release/kforth"
t=arm64-macos-direct
python3 tests/bench/optimization.py "$t" --json /tmp/loop-boundaries.json
python3 tests/bench/native_registers.py --json /tmp/loop-registers.json
python3 bench/shared_optimization.py "$t" --rounds 5 --release-gate --json /tmp/loop-kernels.json
```

The phase-end evaluations also retain finite/unlimited metering ≤1.30 and two-worker/inline ≤0.65 under both policies. Finite metering exceeded its threshold in the prior release. The four sequential diagnosis workloads ran without step charging, so this plan tracks metering separately. Release decisions must record matched-hardware results for Apple ARM64 and Linux ARM64, and identify emulated x86-64 results explicitly. Native x86-64 timing, execution on macOS 13 and the separate Wasm GCD regression remain open until directly qualified. [Metering and host protocols](../evaluations/native-optimization.md#reproduce) · [Worked loop and register exercise](../learning/native-optimization.md)
