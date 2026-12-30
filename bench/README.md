# knotforth benchmarks

Four workloads, each written three times (knotforth, Rust, Python) so that every version performs the same operations and prints the same checksum.

```sh
python3 bench/run.py              # sequential suite
python3 bench/run.py --par        # add the two-worker Mandelbrot comparison
python3 bench/run.py --no-python  # skip CPython, which takes about a minute
python3 bench/run.py --targets native,arm64-macos-direct   # compare kforth backends
python3 bench/run.py --kforth-args="--contracts=off"       # extra arguments for every kforth build
```

The runner needs `kforth`, `rustc` and Python 3.10 or newer. Set `KFORTH` to test a specific compiler binary. Build output goes to a temporary directory.

## Using the runner as a gate

From the repository root on Apple Silicon, build a release compiler and require every requested build and checksum to pass. On GNU/Linux use the direct target for the host.

```sh
cargo build --release --locked
KFORTH="$PWD/target/release/kforth" python3 bench/run.py --strict --json /tmp/bench.json \
    --runs 2 --no-python --targets native,arm64-macos-direct
```

The default exploratory mode prints failures and exits successfully after completing the suite. Strict mode exits 1 if any required observation fails and writes `bench-results.json` in the current directory unless you supply `--json PATH`. Rust is a required reference. Python runs once per workload unless you pass `--no-python`. JSON records the compiler digest, source digests, host, tool versions, arguments, trial order, elapsed nanoseconds, outputs and verdicts. Sample times include process startup. Build times are recorded separately.

`--par` adds paired zero- and two-permit runs of the same compiled task program. The runner reverses the order on alternate rounds. Set `--par-runs N` to override the default of `--runs` rounds. A failed case keeps its first failure and ends sampling for that setting. Other cases continue. With default command settings both bands complete. Pass `--kforth-args=--steps=100000` to reproduce the bounded failure. Use `--timeout` and `--build-timeout` to bound each operation in seconds.

For `--targets wasi,wasm,wasm-direct`, install Wasmtime and Node. The WASI command runs through Wasmtime. The module targets expose a temporary export that calls the same `main` and use the V8 loader shared with `tests/perf`. The supplied sources and three original host reports are preserved at `b8a81d3`. [Control results and reproduction commands](../docs/evaluations/budget-controls.md)

| Benchmark | What it stresses | Checksum |
| --- | --- | ---: |
| `mandelbrot` | Nested loops, `*/` fixed-point arithmetic, stack shuffling across five live values | 96849353 |
| `gcdsum` | Word calls, `mod`, nested counted loops | 84622840 |
| `xorshift` | Shifts, `xor` and wrapping addition in one tight loop | -10284706 |
| `sieve` | Byte buffer reads and writes through `&` and `&mut` loans, a `variable` | 2354940 |

Recorded runs: [Apple Silicon](results-mac.txt), [Linux x86-64](results-linux-x86_64.txt) and [Linux arm64](results-linux-arm64.txt). The [budget and optimization design](../docs/tech-direction/budgets-and-optimization.md) uses this suite for its gates.

## First results

Measured on a two-core x86-64 Linux VM with knotforth 0.12.0 at `4948666` and rustc 1.97. Median of five runs. Run the suite on your own machine before quoting numbers.

| Benchmark | knotforth | Rust | Python |
| --- | ---: | ---: | ---: |
| `mandelbrot` | 0.284 s | 0.289 s | 38.0 s |
| `gcdsum` | 0.436 s | 0.452 s | 2.9 s |
| `xorshift` | 0.167 s | 0.173 s | 21.3 s |
| `sieve` | 0.245 s | 0.062 s | 3.4 s |

The three integer workloads match hand-written Rust because the native target generates Rust and LLVM optimises both the same way. The sieve is about four times slower: buffer access goes through managed storage with runtime bounds, byte-range and slot checks.

## Concurrency

`kf/mandelbrot-par.kf` runs the same `band` word as two tasks. The frozen pre-policy build passed checking and exhausted its shared 100,000-step allowance. The command now defaults to unlimited steps and starts. This workload needs about 4.8 billion steps.

With `STEP_LIMIT` raised in a private copy of the compiler (not in this repository), the same program gave these single-run times on the same VM:

| Run | Time |
| --- | ---: |
| knotforth sequential, unmetered | 0.28 s |
| knotforth tasks, `KFORTH_WORKERS=0` (inline) | 48.9 s |
| knotforth tasks, `KFORTH_WORKERS=2` | 266.7 s |
| Rust, two threads | 0.15 s |
| Python, two processes | 16.8 s |

The private inline task sample took about 170 times the sequential time. Dispatch, task ownership and instruction charging all changed between these runs. The two-permit sample also added scheduling and contention. Measuring the cost of charging alone requires running the same task program, at the same worker count, with the counter enabled and disabled.

Workers cannot spawn tasks or use channels, so message-passing benchmarks such as a thread ring are not expressible today.

Use `python3 bench/command_budgets.py --targets native,arm64-macos-direct --rounds 3 --json /tmp/policy.json` for the paired finite, unlimited and sequential control. [Measured distributions and decisions](../docs/evaluations/command-budgets.md)
