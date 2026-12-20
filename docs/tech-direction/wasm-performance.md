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

## Phase 16 · Preregistered comparison

[ADV-HOSTS-012](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-012.md) asks whether the direct route still shortens the wait for a correct result after adding the portable language features. Run `node tests/perf/run.mjs --full` on one quiet host. Use the [Phase 15 timers](#timers) and [decision rule](#decision-rule) unchanged. Keep the original two inputs, hot loops and REPL trials. Do not pool programs or compare speeds across revisions.

| Order | Source and export | Repeated inputs | Independent expectation |
| --- | --- | --- | --- |
| 1 | [Math](../../examples/math.kf) · `calculate` | Original 256 pairs | Signed low 32 bits of the squared sum |
| 2 | [Numbers](../../examples/numbers.kf) · `signed-pair` | Original 256 pairs | Signed low 32 bits of remainder minus truncated quotient |
| 3 | [Branch](../../examples/guard.kf) · `share` | 0, 4, −5, 3, 0, −3, 1, −1 | 0, 25, −20, 33, 0, −33, 100, −100 |
| 4 | [Managed buffer](../../tests/fixtures/buffer.kf) · `write` | Bytes 0 through 255 | Each call allocates a byte, writes it and reads it back |
| 5 | [Persistent cells](../../tests/fixtures/direct-storage.kf) · `alias` | 1, 0, −1, 0 | Increment A for nonzero, B for zero. A starts at −3 and B at 9. Return the updated cell. |
| 6 | [Output](../../tests/fixtures/output.kf) · `scalar` | 65, 233, 8364, 128578, 0, 65279, 1114111, 10 | Return the input and publish its exact UTF-8 bytes |

**Correctness before clocks.** Build both routes for all six programs before collecting samples. Require import-free, valid modules and check one full input table against independent answers. Substitute a constant answer and require a mismatch for each route and program. Check division by zero, invalid bytes, an invalid buffer move with rollback, invalid Unicode and successful recovery outside the clocks. Compare every distinct output byte sequence using a host encoder. Use fresh working directories for cold builds and distinct processes for each startup. Require matching module digests from preflight through every cold and warm build. Reject an incomplete or unmatched run as a whole.

**State.** Start with a fresh instance per measured module. Use the first table entry for first call. Restart the input index at zero for warmup and again for the measured batch, carrying committed cells through all three stages. Check every integer, plus `value() = 100 × A + B` and the last output snapshot after each stage. Time output production inside Wasm. Exclude getter calls, copying, byte comparison, trap probes and verification from the batch. A batch still includes the JavaScript loop, typed arrays and one export call per iteration.

**Comparison.** Keep all seven pairs, alternating Rust first on even rounds starting at zero. Compute startup per sample as compile + instantiate + first call. Add that sample's cold or warm build for a first-result estimate. These sums exclude Node launch, module file reads, input preparation and the gaps between clocks. Both estimates use startup for the same bytes. Browser page load falls outside the protocol. Summarize the individual stages, sums and million-call batch in nanoseconds with median and full range. Require disjoint ranges and a median change of at least 20% versus Rust for each timing claim. Compare bytes separately. A smaller build alone cannot justify changing the CLI default. Consider the [browser parity evidence](../evaluations/phase-16.md), work limits and any repeated-call regressions. A default change needs its own decision.
