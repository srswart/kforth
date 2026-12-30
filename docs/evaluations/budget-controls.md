# Benchmark and cancellation controls

The benchmark now detects a broken compiler even if the independent Rust reference succeeds. A compiled task can observe cancellation without spending an instruction step. Public task commands still use the existing finite budget. This phase establishes the controls needed to measure a future change in charging policy.

## Benchmark observations

The original runner, four workloads, two-task Mandelbrot variant, reference sources and three host reports are frozen at `b8a81d3`. The first strict run used `3510ab6`. The second used `3a3355c`, after the runtime change. Both used two trials per workload on macOS 27.3 ARM64 with the Rust-emitting `native` target, `arm64-macos-direct` and the independent Rust implementation. Each of the 24 samples per run matched its expected integer. Elapsed times, compiler hashes and individual outputs are in the [before](../../arrive/evidence/budget-controls/before.json) and [after](../../arrive/evidence/budget-controls/after.json) reports.

| Workload | Expected signed result | Before | After |
| --- | ---: | ---: | ---: |
| Mandelbrot | 96849353 | 6/6 | 6/6 |
| GCD sum | 84622840 | 6/6 | 6/6 |
| xorshift | −10284706 | 6/6 | 6/6 |
| byte sieve | 2354940 | 6/6 | 6/6 |

A further single trial per workload included the Python reference. Both knotforth targets, Rust and Python produced the expected checksums (16/16). [All references](../../arrive/evidence/budget-controls/all-references.json)

In the broken-compiler exercise, knotforth failed to build and Rust returned the expected integer. Exploration exited 0 and strict mode exited 1. [Failed-build record](../../arrive/evidence/budget-controls/failed-build.json)

Wasmtime/WASI, Node/V8 Wasm, Node/V8 Wasm-direct and the Rust reference passed all four workloads (16/16). The original engine smoke check also returned −10284706 on all four xorshift invocations. The existing Wasm timing command now has a CI check that compiles and measures the math example through its normal entry point. [Full engine run](../../arrive/evidence/budget-controls/all-engines.json) · [Initial smoke check](../../arrive/evidence/budget-controls/engines.json)

The two-task Mandelbrot program built on both Apple-hosted command targets. Both exhausted the public instruction budget at zero and two worker permits. Strict mode exited 1 and retained all four diagnostics alongside the successful reference. The frozen reports also contain private high-limit, single-run timings. Those samples change multiple variables and cannot isolate the cost of charging. The historical Linux ARM64 report has no same-host Rust-native reference. [Bounded parallel run](../../arrive/evidence/budget-controls/bounded-parallel.json) · [Original reports and workload descriptions](../../bench/README.md)

## Cancellation observations

With two worker permits, a synchronized runtime test waits until the first worker holds an owned String. A sibling fails. Dropping the outstanding job signals cancellation and joins the worker. The test witnessed release of the last strong owner, zero outstanding jobs and permits, an untouched instruction allowance and a successful job in a fresh submission. At zero permits a terminating child runs inline. Its nested submission restores the caller's remaining 99,999 steps on return, and the restoration guard also survives unwind. [Runtime tests](../../src/runtime/tasks.rs)

The compiled control sends an owned String into a loop and joins the sibling that divides by zero. On Apple Silicon both the Rust-generated command and the direct command exited 101, with empty stdout and the sibling's diagnostic. Deleting just the spinning word's back-edge poll in the generated program caused each executable to exceed the two-second deadline. The passing commands have a ten-second deadline. The fixture selects poll-only generation internally. An emission test also checks direct calls, execution tokens and spawn in all three native-direct assembly outputs. [macOS command observations](../../arrive/evidence/budget-controls/cancellation-macos.json) · [Compiler fixture](../../tests/bench/cancellation.rs)

The same four compiled observations passed in a Debian Bookworm ARM64 container on this laptop. [Linux ARM64 command observations](../../arrive/evidence/budget-controls/cancellation-linux-arm64.json)

The x86-64 controls also passed under QEMU user-mode emulation. The compiler emitted x86-64 assembly and Rust source from the same owned-String fixture at `b630841`. An ARM64 Bookworm container cross-compiled the Rust command and runtime archive for `x86_64-unknown-linux-gnu`, linked the direct command with x86-64 GCC, and executed both ELF variants using `qemu-x86_64 -L /usr/x86_64-linux-gnu`. Each good command retained the sibling diagnostic. Both missing-poll variants timed out. This establishes functional behavior under emulation. Native x86-64 hardware qualification remains open. [Emulated x86-64 command observations](../../arrive/evidence/budget-controls/cancellation-linux-x86_64-emulated.json)

## Reproduce from the repository root

```sh
cargo build --release --locked
export KFORTH="$PWD/target/release/kforth"
python3 bench/run.py --strict --runs 2 --no-python --targets native,arm64-macos-direct --json /tmp/sequential.json
python3 bench/run.py --strict --runs 1 --targets native,arm64-macos-direct --json /tmp/references.json
python3 bench/run.py --strict --runs 1 --no-python --timeout 60 --targets wasi,wasm,wasm-direct --json /tmp/engines.json
python3 bench/run.py --strict --runs 1 --par --par-runs 2 --no-python --targets native,arm64-macos-direct --json /tmp/bounded.json xorshift
python3 -m unittest discover -s tests/bench
cargo test --locked --lib poll_only
cargo test --locked --lib inline_child_restores_submission_on_return_and_unwind
python3 tests/bench/cancellation.py
```

The bounded command should exit 1. The other checks should exit 0. Substitute the host's direct target on GNU/Linux. The engine check needs Node, Wasmtime and the project's Wasm toolchain. To repeat the before and after observations, build the release compiler in a checkout of the recorded revision and point `KFORTH` at that compiler. The runner uses zero warm-up rounds. Sample durations include startup and serve as observations for these runs. A throughput claim needs matched worker counts and charging policies on the same host.

[Exercise and worked trace](../learning/budget-policy.md)
