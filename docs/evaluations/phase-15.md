# Phase 15 · Wasm measurements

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
```

The report prints median [minimum, maximum] in nanoseconds and bytes. The raw file records revision, CPU, tool versions, flags, input and binary hashes, every round and the batch settings. For the original protocol and CLI use the revision recorded in the baseline. See [lessons 67 and 68](../learning/phase-15.md).
