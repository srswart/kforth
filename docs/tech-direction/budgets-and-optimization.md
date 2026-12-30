# Execution budgets and shared optimization

**Command budget policy and both optimization stages are implemented and measured.** Level one remains opt-in. The [native loop follow-up](native-loop-efficiency.md) plans the next improvements. This design covers two pieces of work in order: make the step budget a policy that long-running commands can lift, then add one optimization layer that every direct backend shares. The [benchmark suite](../../bench/README.md) supplies the evidence and the acceptance gates.

The [implementation review](budgets-and-optimization-review.md) records the counterexamples, recommended policy decisions and qualification gates for the [planned advances](../roadmap.md#execution-budgets-and-shared-optimization).

## Evidence

Medians of seven runs of the four `bench/` programs, in seconds. Every checksum matched.

| Benchmark | Mac native | Mac direct | Linux x86-64 native | Linux x86-64 direct |
| --- | ---: | ---: | ---: | ---: |
| `mandelbrot` | 0.180 | 2.248 | 0.405 | 4.927 |
| `gcdsum` | 0.218 | 0.806 | 0.563 | 1.068 |
| `xorshift` | 0.135 | 1.364 | 0.217 | 0.826 |
| `sieve` | 0.147 | 0.674 | 0.326 | 1.741 |

`bench/kf/mandelbrot-par.kf` runs the same kernel as two tasks. In the original baseline it passed `kforth check` and failed with `instruction budget exceeded` on `native` and on all three native-direct targets. With `STEP_LIMIT` raised in a private copy of the compiler, single runs on a two-core x86-64 Linux VM gave:

| Run | Time |
| --- | ---: |
| Sequential, unmetered | 0.28 s |
| Tasks, `KFORTH_WORKERS=0` | 48.9 s |
| Tasks, `KFORTH_WORKERS=2` | 266.7 s |
| Hand-written Rust, two threads | 0.15 s |

The private inline task sample took about 170 times the sequential time. The two-worker sample took about five times the inline time. These comparisons change dispatch or scheduling as well as charging. Isolating charging requires the same task program and worker count with the counter enabled and disabled.

## Performance tests

The suite lives in [`bench/`](../../bench/README.md). The supplied inputs and original host reports are frozen at `b8a81d3`. See the [control results](../evaluations/budget-controls.md). An evaluation of this design should run it before and after each advance and compare against the recorded baselines.

| Path | Contents |
| --- | --- |
| [`bench/run.py`](../../bench/run.py) | Builds and times every version, and rejects a run whose checksum differs |
| [`bench/kf/`](../../bench/kf) | `mandelbrot.kf`, `gcdsum.kf`, `xorshift.kf`, `sieve.kf` and the two-task `mandelbrot-par.kf` |
| [`bench/rust/`](../../bench/rust), [`bench/python/`](../../bench/python) | The same workloads, operation for operation, as baselines |
| [`results-mac.txt`](../../bench/results-mac.txt) | Apple Silicon baseline: `native`, `arm64-macos-direct`, Rust, Python |
| [`results-linux-x86_64.txt`](../../bench/results-linux-x86_64.txt) | Two-core cloud VM baseline: `native`, `x86_64-linux-direct`, Rust, Python |
| [`results-linux-arm64.txt`](../../bench/results-linux-arm64.txt) | `arm64-linux-direct` only; that host had no Rust toolchain |

Expected checksums are 96849353 (`mandelbrot` and `mandelbrot-par`), 84622840 (`gcdsum`), -10284706 (`xorshift`) and 2354940 (`sieve`).

```sh
KFORTH=$PWD/target/release/kforth python3 bench/run.py --par --no-python \
    --targets native,arm64-macos-direct
```

Use the direct target that matches the host. `--kforth-args` passes extra arguments to every `kforth build`, which lets the suite select supported `--steps` and `--opt` settings.

Each gate in this document reads from that output:

| Gate | Compare |
| --- | --- |
| `mandelbrot-par` completes | Both `KFORTH_WORKERS` lines under "mandelbrot, two workers" show a time instead of `instruction budget exceeded` |
| Metering overhead | The same `mandelbrot-par` command and zero permits with charging enabled and disabled under the proposed policy |
| Two-worker scaling | The `KFORTH_WORKERS=2` time against the `KFORTH_WORKERS=0` time |
| Direct against `native` | The two knotforth lines for each of the four sequential benchmarks |

Limits of the suite as it stands:

- The frozen reports contain one private high-limit observation per setting. The strict runner now alternates paired worker settings over repeated rounds. The command now completes by default. See the [policy and measured ratios](../evaluations/command-budgets.md).
- All workloads are `i32` loops and one byte buffer. Strings, records, sequences, maps and channels are not measured.
- The cloud VM numbers vary by 10 to 30 percent between runs. Judge a gate by the ratio within one run on one machine, never across result files.
- Timings include process startup, which is a few milliseconds against runs of 0.1 seconds or more.

## Part 1 · Budgets

### Current behavior

- [tasks.rs](../../src/runtime/tasks.rs) fixes `STEP_LIMIT` at 100,000, `START_LIMIT` at 64, `LIVE_LIMIT` at 8 and `TRANSFER_LIMIT` at 1 MiB. One `Budget` of atomics is shared by the parent and its workers.
- The [Rust emitter](../../src/backend/mod.rs) sets `concurrent` when a program has owned exports, compiled tests, tasks or channels, or contracts. A concurrent program gets `tasks::tick()?` before every checked instruction.
- The [native emitter](../../src/backend/arm64_macos/mod.rs) uses the same rule in `command_meter` and calls the `kf_tick_v1` runtime helper before every instruction.
- [Direct Wasm](../../src/backend/direct/tasks.rs) loads `STEP_LIMIT` into a global at each public entry.
- `tick` has a second job. It polls `cancelled`, which is how a dropped `Job` stops its worker.

The limit exists for sessions where a runaway program holds something the user needs: the REPL, the browser thread, a Wasm export called by a host, and test and law runs. A standalone command that the user started and can interrupt has no such constraint, yet using `spawn` once puts it under the interactive limit.

### Goals

1. A native or WASI command can run for as long as its user allows, with or without tasks.
2. Interactive, browser, test and Wasm-export behavior stays exactly as it is, including every boundary fixture.
3. A metered program costs a small constant factor over an unmetered one.
4. Two workers on independent work approach twice the throughput of one.

### Design

The following B1–B4 text preserves the proposal. The [implemented policy](../evaluations/command-budgets.md) records command-only overrides, exact fault sites and the worker-credit bound.

**B1 · Budget as policy.** Replace the constants with a `Limits` value chosen by the driver and written into the artifact.

| Context | Steps | Starts | Live | Notes |
| --- | --- | --- | --- | --- |
| REPL, playground, debugger | 100,000 | 64 | 8 | Unchanged |
| `kforth test`, laws | 100,000 | 64 | 8 | Unchanged |
| Wasm exports (`wasm`, `wasm-direct`) | 100,000 | 64 | 8 | Unchanged; the host cannot interrupt a call |
| Commands (`native`, `wasi`, native-direct) | Unlimited | Unlimited | 8 | New default |

`kforth build --steps=N|unlimited` overrides the step limit for any target. The native emitters already publish `kf_command_meter` as one byte; widen it to the limit record. "Metered" becomes "the step limit is finite" instead of "the program uses tasks". Text, transfer, buffer and image work limits keep their own counters and are out of scope, but they should move into the same `Limits` record so a later change needs no new plumbing.

**B2 · Charge per block.** Give each checked instruction a `steps` weight, initially 1. A block is a maximal run of instructions between control markers (`If`, `Else`, `Then`, `Begin`, `LoopTest`, `Repeat`). At block entry the emitter charges the sum of the weights once.

A run that completes executes every block it enters in full, so it is charged exactly what per-instruction ticking charges. A run exceeds the limit under block charging if and only if it exceeds it under ticking. Two things change, both only on a failing run: exhaustion is reported at the first instruction of the block, and instructions earlier in that block do not execute. The existing rollback rules already discard a failed call's tentative effects. The interpreter keeps exact per-instruction counting, since `remaining` is visible while stepping.

| Backend | Today | Proposed |
| --- | --- | --- |
| Rust emitter | `tasks::tick()?` per instruction | `tasks::charge(n)?` per block |
| Native-direct | `kf_tick_v1` helper call per instruction | Inline subtract on a counter in the context; helper only on underflow |
| Wasm-direct | Per instruction against a global | Per block against the same global |

**B3 · Worker-local allowance.** Each thread keeps a plain local counter and refills it from the shared atomic in leases. A worker returns its unused lease when it finishes.

- With a finite limit at or below 100,000, the lease is the block charge itself. Behavior and totals are exact, as today, with fewer atomic operations.
- With a larger finite limit, the lease is 4,096 steps. Exhaustion may be reported up to `live workers × 4,096` steps early, because another worker can hold an unused lease. Document that slack as part of the contract for large limits.
- With no limit there is no counter and no shared write.

**B4 · Cancellation without ticks.** An unmetered worker never calls `tick`, so dropping its `Job` would wait for it indefinitely. Emit a cancellation poll at loop back-edges and before calls: one relaxed load of the flag. Metered code polls on lease refill and at the same sites.

### Verification

- Every existing boundary fixture passes unchanged under the bounded policy, including the ninth live job, the 65th start and the one-extra-step case in [task-work.kf](../../tests/fixtures/task-work.kf).
- A new fixture straddles the limit inside one block and asserts the same pass or fail outcome as the interpreter.
- `mandelbrot-par` completes with checksum 96849353 on `native` and each native-direct target.
- Proposed gates: a metered sequential run costs at most 1.3 times the unmetered run, and two workers finish `mandelbrot-par` in at most 0.65 times the one-worker time on a machine with two free cores.

## Part 2 · Shared optimization

### Why the direct code is slow

The disassembled x86-64 build of `xorshift.kf` shows a direct translation of each checked instruction:

- Every value has a home slot in memory. Each operation loads its inputs and stores its result.
- `dup` copies one slot to another.
- `13 lshift` stores 13, reloads it, compares it with 31 and branches to `kf_bad_shift` on every iteration.
- The constant `rounds` is a called word with its own frame.
- `step` is called through the memory ABI: arguments copied to a scratch array, a frame built, and a status tested on return.
- The loop back-edge moves three values through temporary slots, costing six loads and six stores.

The Rust-backed target hides all of this because LLVM optimizes the generated Rust.

### Where each piece belongs

Four consumers read the checker's `Word` and `Instruction` lists: the interpreter, the Rust emitter, direct Wasm, and the native emitter that serves three machines through `NativeMachine`. Work that depends only on the program goes in one pass ahead of them. Work that depends on the CPU stays in the emitter.

| Work | Layer |
| --- | --- |
| Inline constants and small words | Shared pass |
| Fold and propagate constants | Shared pass |
| Elide copies from stack shuffles | Shared pass |
| Remove unused pure values | Shared pass |
| Liveness | Shared analysis |
| Register allocation | Shared algorithm, per-machine register set |
| Immediates, check elision, branch fusion, call convention | Native emitter |

The checker's output remains the verified form of the user's program. The pass works on a copy and never feeds back into checking.

### The pass

Add `src/optimizer/` with `optimize(words) -> Optimized`. The result reuses `Word` and `Instruction` so emitters need few changes, and adds two things:

- `steps` on each instruction (from B2). When a pass removes or merges an instruction, its weight moves to a surviving instruction in the same block. Step totals are therefore unchanged by optimization.
- `known`, a per-word table from value ID to a constant `i32` where one is proven.

Passes, in order:

1. **Constant words.** A call to a word whose body is a single `Integer` becomes that `Integer`.
2. **Word inlining.** knotforth has no recursion, so the call graph is acyclic and bottom-up inlining terminates. Inline a callee below a size threshold by renumbering its value IDs into the caller's frame and remapping branch indices. A word that is also a quotation, `execute` or `spawn` target keeps its out-of-line body. Add the call site's `prefix_len` to inlined `Depth` queries. Each inlined instruction keeps its own span and gains the call site's span, so a failure still reports the callee position followed by the call, as `kf_record_call` does now.
3. **Folding.** Evaluate integer operations on known inputs with the same code the runtime uses, including [division.rs](../../src/runtime/division.rs). Never fold an operation that would trap: a zero divisor or an out-of-range shift count stays in place and fails at run time at its own position.
4. **Copy elision.** For `i32` values, `Dup`, `Swap`, `Stack`, `ToReturn`, `FromReturn` and `PeekReturn` only rename. Record the alias, rewrite later uses and drop the instruction. Owners are never touched.
5. **Dead values.** Remove an integer operation that cannot trap and whose result is unused.

A validator runs after the pass in debug builds and in tests. It confirms that every owner is still consumed exactly once, every branch index is in range and every block's weight total matches the unoptimized word.

### Native emitter

- **E1 · Immediates and check elision.** Where `known` gives a constant operand, use an immediate and skip the shift-count or zero-divisor check.
- **E2 · Register allocation.** Compute liveness in shared code and run linear scan over `i32` values, parameterized by a register set per machine: callee-saved `x19`–`x28` on AArch64 (never `x18`), and `rbx` and `r12`–`r15` on x86-64. Spills use the home slots [frame.rs](../../src/backend/arm64_macos/frame.rs) already reserves. Owner handles stay in slots at first.
- **E3 · Internal call convention.** Keep the versioned memory ABI for entries, quotation targets, workers and test probes. Add a second entry per word for direct calls that passes the first integer arguments and the result in registers.
- **E4 · Branch fusion.** When a comparison's flag has one use and that use is `If` or `LoopTest`, branch on the comparison instead of materializing `-1` or `0`.

Direct Wasm gains passes 1 to 5 without emitter changes; the Wasm engine allocates registers. The Rust emitter keeps consuming unoptimized words and takes only the block charge from B2.

### Controls

`kforth build --opt=0|1`. The interpreter, REPL and debugger always run unoptimized words so stepping follows the source. Compiled tests use the same level as the build they qualify. Direct targets default to 1 once the gates below hold.

### Invariants and verification

For every program, at both levels and on every backend:

1. Results and output bytes are identical.
2. A failing run reports the same failure kind at the same source byte, with the same call positions.
3. A successful run consumes the same number of steps and the same text, buffer and transfer work.

Check these by running the existing parity suite at `--opt=0` and `--opt=1` and comparing, and by running the `bench/` suite as a gate. Proposed gates, as targets to confirm by measurement: after passes 1 to 5 and E1, direct is within 5 times `native` on all four benchmarks; after E2 to E4, within 2.5 times.

## Suggested advances

| Order | Advance | Outcome |
| --- | --- | --- |
| 1 | `Limits` record and `--steps` | Command targets default to unlimited; `mandelbrot-par` completes |
| 2 | `steps` weight and block charge | Metered overhead gate holds on all backends |
| 3 | Worker leases and cancellation polls | Two-worker gate holds |
| 4 | Optimizer skeleton, validator, `--opt`, differential harness | No transformation yet; parity at both levels |
| 5 | Constant words, folding, `known`, E1 | |
| 6 | Copy elision and dead values | |
| 7 | Word inlining with call-site spans | First gate: within 5 times `native` |
| 8 | Liveness and linear scan on AArch64, then x86-64 | |
| 9 | Internal call convention and branch fusion | Second gate: within 2.5 times `native` |

## Open decisions

- Whether commands default to unlimited steps or to a large finite limit.
- Whether `START_LIMIT` should also lift for commands. Without that, a command cannot start more than 64 tasks over its lifetime.
- Whether reporting exhaustion at the start of a block is acceptable, or whether a failing block should be replayed with exact ticks to recover the precise position.
- The inlining threshold, which trades speed against code size. Size may matter more than speed on small targets.

## Shared stage implementation

Direct builds and compiled tests now accept `--opt=0|1` on all four direct targets. Level zero is the default. Each lowered logical instruction retains its original charge and source location, including calls and scalar instructions whose physical work disappears. Join and loop-carried values conservatively lose constant facts. The shared pass inlines bounded scalar subtrees and keeps public and indirect entries callable. Two-result division retains its ordinary lowering. The [intermediate gate](../evaluations/shared-optimization.md) records the per-kernel verdicts and the [worked trace](../learning/shared-optimization.md) compares source and physical execution.

## Native stage implementation

At level one the native emitters allocate live i32 values, specialize eligible scalar calls and fuse single-use comparison branches. All four direct targets retain level zero by default. The [release evaluation](../evaluations/native-optimization.md) records the per-kernel ceiling, metering, worker scaling, compatibility controls and outstanding hardware qualification.
