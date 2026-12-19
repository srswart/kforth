# Phase 15 measurement protocol

Freeze these choices before measuring the direct compiler. The question is how long it takes to get a correct first result from a short program and how that cost compares with repeated calls.

## Inputs and controls

- Use the release CLI, [math.kf](../../examples/math.kf) `calculate(a,b)` and [numbers.kf](../../examples/numbers.kf) `signed-pair(a,b)`. Vary the two arguments at runtime, including negative values, zero dividends and signed limits. Divisors in timed calls are nonzero.
- The independent oracle computes `(a+b)²` or `(a remainder b) − (a quotient b)` using JavaScript BigInt with truncation towards zero. Wrap only the answer to signed 32 bits. Test for a changed output with a changed input. Reject a constant implementation and a reversed subtraction.
- Validate each module and compare every returned integer with its expected answer, including warmup. Stop on unexpected results, traps or changed bytes between cold and warm builds. Keep failures separate. Never select the fastest correct subset.

## Timers

Use seven rounds per example and backend. Alternate backend order, starting with Rust. Run serialized on one host. Record nanoseconds, binary and source digests, artifact bytes, tool versions and OS/CPU. Use the default release profile and no extra Rust flags.

1. **Cold build** starts the CLI in a fresh empty working directory. Rust dependencies and the toolchain are already installed. Filesystem caches are left alone. **Warm build** immediately repeats the same command there. Both include process startup and file I/O.
2. **Startup** uses a fresh Node process per module. Start after reading bytes and preparing inputs. Measure module compilation, instantiation and the first exported call separately. No disk I/O or Node startup in these three clocks.
3. **Repeated calls** use 100,000 warmup calls and 1,000,000 measured calls. Include the JavaScript loop, typed array reads and writes, and the Wasm boundary. Check the results after the clock stops. Keep the single call as a noisy observation.
4. **Terminal REPL** measures a separate process with definitions, one or 100 inputs, stack printing and a `drop` after each. Check every line. This includes startup and pipes. Do not divide this time by Wasm call time.

## Decision rule

Report medians and full ranges. Flag a difference only for at least a 20% change in median relative to Rust **and** disjoint observed ranges. This descriptive threshold is a practical choice for the prototype. No statistical significance or general speed claim follows from it. Compare bytes separately. Rerun the Rust reference alongside the direct emitter with the same final CLI. Preserve the original baseline as its own run.

Do not use timings from CI as a performance gate. Compare matched browser exports and traps independently of these Node timings. A useful size or build result justifies another experiment only when the two routes agree with independent answers.
