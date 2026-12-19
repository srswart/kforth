# Phase 15 · Wasm measurements

**The direct compiler reduced build times and module sizes for both programs.** Repeated-call timings overlapped. These results support extending the experiment to one more language feature while keeping Rust as the default.

## Matched comparison

The [paired run](phase-15-comparison.json) at `60f1dd6` used both targets of the same release CLI. Each example had seven fresh builds and seven immediate rebuilds per target. Each row shows a median. All times are milliseconds. The two byte columns refer to complete modules, including all exports.

| Program | Cold Rust | Cold direct | Warm Rust | Warm direct | Rust bytes | Direct bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [math.kf](../../examples/math.kf) | 135.58 | 2.79 | 22.31 | 2.05 | 371 | 120 |
| [numbers.kf](../../examples/numbers.kf) | 129.33 | 2.30 | 18.61 | 2.03 | 32,748 | 515 |

The Rust cold medians were 48.7 and 56.1 times the corresponding direct medians. The two cold ranges were 111.62–347.96 vs 2.16–7.58 ms for math and 117.02–189.36 vs 2.13–2.56 ms for numbers. A cold build starts in an empty working directory with an installed toolchain. A warm Rust build reuses Cargo artifacts. The direct route emits and validates bytes again. Both include launching the CLI and writing the module.

| Program | Route | Wasm compilation | Instantiation | First call | Million calls | Million-call range |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Math | Rust | 0.349 | 0.100 | 0.088 | 15.69 | 7.30–27.04 |
| Math | Direct | 0.328 | 0.075 | 0.105 | 10.02 | 7.06–22.45 |
| Numbers | Rust | 0.426 | 0.104 | 0.135 | 8.81 | 8.22–11.91 |
| Numbers | Direct | 0.364 | 0.063 | 0.098 | 8.18 | 7.88–12.20 |

**What changed for a running program?** By the [preselected rule](../tech-direction/wasm-performance.md#decision-rule), both build stages and module sizes differed clearly. Of the runtime stages, only the first `signed-pair` call crossed the threshold. A single call includes the first JavaScript invocation on a fresh instance. Treat it cautiously. Both batch ranges overlap. For an already deployed module we have no reliable evidence of faster repeated execution.

**Correctness.** All 28 timed batches and warmups matched independent BigInt answers on a rotating table of 256 input pairs. The same example sources and Rust artifacts matched the first run. Separately, Chromium 156 ran 45 calls per route across five modules, including overflow, negative inputs, shift counts and division by zero. Each route matched the expected values and five expected traps and required no imports. All four modules in the local offline comparison page matched the recorded digests.

**Limits.** The measurements use Node on one shared Linux host. Browser checks cover correctness. The loop includes JavaScript and typed array accesses. The examples differ in the number of functions and failure paths. Rust supplies runtime facilities, including panic handling, while the direct route can trap with Wasm instructions and emits no linear memory. The large size difference for numbers need not carry over to larger programs. The measured emitter supported only straight-line integer programs. The [current subset](../tech-direction/prototype-contract.md#direct-wasm-experiment) has since expanded.

**Recommendation.** Test checked conditionals next. Require equal results and traps on both branches, including a failure in an unchosen branch, before comparing performance again.

## Rust baseline

The original [seven rounds](phase-15-baseline.json) used the release CLI at `46c0517` on Linux x86-64, an AMD EPYC 9V74, Rust 1.100.1 and Node 24.22.3. The [measurement protocol](../tech-direction/wasm-performance.md) fixes the inputs, controls and decision rule. These are medians. Times are in milliseconds.

| Export | Cold build | Warm build | Bytes | Compile | Instantiate | First call | Million calls |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `calculate` | 134.05 | 19.19 | 371 | 0.329 | 0.082 | 0.083 | 15.76 |
| `signed-pair` | 150.86 | 19.19 | 32,748 | 0.539 | 0.150 | 0.145 | 9.62 |

A new CLI build dominated first use on these programs. The cold build ranges were 113.70–264.14 ms and 134.45–187.42 ms respectively. The million-call ranges were 7.41–20.00 ms and 8.53–10.51 ms. `numbers.kf` contains more exports and failure paths than `math.kf`, so the byte difference cannot be attributed to division alone.

A separate terminal process with one input took 2.36 ms for math and 2.53 ms for numbers. With 100 inputs those medians were 5.25 ms and 8.91 ms. These include printing and discarding the results. Every stack and Wasm answer matched. No timed round was discarded.

## Reproduce the measurements

Use the repository root, a stable Rust toolchain with `wasm32-unknown-unknown` installed, Git and Node 22 or later. Use a clean checkout and the default release settings. Set `KFORTH` to the CLI path if Cargo uses a custom output directory. Keep the machine idle.

```sh
cargo build --release --locked
node tests/perf/perf.test.mjs
node tests/perf/run.mjs --baseline > baseline.json
node tests/perf/run.mjs --report baseline.json
node tests/perf/run.mjs --compare > comparison.json
node tests/perf/run.mjs --report comparison.json
```

An asterisk marks a difference that passed the decision rule. The report prints median [minimum, maximum] in nanoseconds and bytes. The raw file records revision, CPU, tool versions, flags, input and binary hashes, every round and the batch settings. For the original protocol and CLI use the revision recorded in the baseline. See [lessons 67 and 68](../learning/phase-15.md).
