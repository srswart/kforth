# Shared optimization · intermediate performance gate

**Level one stays opt-in.** All 144 timed kernel executions produced their frozen checksums. Apple ARM64 and the Linux ARM64 VM each passed three of the four per-kernel 5× ceilings. Both missed on xorshift. The emulated x86-64 runs establish behavior. Native x86-64 throughput remains open. Direct Wasm showed a regression on GCD alongside improvements on other kernels.

## Measured runs

Wall-clock seconds are medians of three fresh process executions per artifact. Each trial rotated the order of direct level zero, direct level one and the Rust-backed knotforth compiler. The ratio divides the level-one median by the reference median. Native commands use the unlimited policy. The Wasm reference uses the same Node executable and export driver. Times include process and engine startup. The machine was an Apple M5 Max running macOS 27.3. Linux ran in Docker on that laptop. Qualification jobs overlapped and the machine had no exclusive CPU reservation.

| Route | Kernel | Level 0 (s) | Level 1 (s) | Reference (s) | Level 1 / reference |
| --- | --- | ---: | ---: | ---: | ---: |
| Apple ARM64 | mandelbrot | 2.573 | 0.917 | 0.195 | 4.70× |
| Apple ARM64 | gcdsum | 0.893 | 0.868 | 0.240 | 3.62× |
| Apple ARM64 | xorshift | 1.518 | 0.980 | 0.149 | 6.57× |
| Apple ARM64 | sieve | 0.812 | 0.672 | 0.189 | 3.56× |
| Linux ARM64 VM | mandelbrot | 2.862 | 0.944 | 0.210 | 4.49× |
| Linux ARM64 VM | gcdsum | 0.902 | 0.890 | 0.271 | 3.29× |
| Linux ARM64 VM | xorshift | 1.493 | 0.976 | 0.153 | 6.40× |
| Linux ARM64 VM | sieve | 0.830 | 0.678 | 0.165 | 4.11× |
| Linux x86-64, emulated | mandelbrot | 27.276 | 6.996 | 0.360 | 19.41× |
| Linux x86-64, emulated | gcdsum | 3.352 | 2.833 | 0.616 | 4.60× |
| Linux x86-64, emulated | xorshift | 7.076 | 3.741 | 0.234 | 16.02× |
| Linux x86-64, emulated | sieve | 13.342 | 11.675 | 2.749 | 4.25× |
| Wasm, Node | mandelbrot | 0.333 | 0.313 | 0.477 | 0.66× |
| Wasm, Node | gcdsum | 0.310 | 0.603 | 0.464 | 1.30× |
| Wasm, Node | xorshift | 0.418 | 0.379 | 0.270 | 1.40× |
| Wasm, Node | sieve | 0.180 | 0.154 | 0.334 | 0.46× |

Each executable was first built in a fresh benchmark output tree and then rebuilt in place. The compiler, runtime archive and dependency cache were already installed. Warm direct builds still link the program. For Apple xorshift, the level-zero and level-one artifacts were 395,696 and 395,600 bytes, with clean/warm build times of 82/83 ms and 79/81 ms respectively. Linux ARM64 grew from 1,932,240 to 1,932,720 bytes. The raw files contain every build, source and executable fingerprint, paired trial ratio and checksum. Each run also rejected a deliberately incorrect result. [Apple](../../arrive/evidence/shared-optimization/macos.json) · [Linux ARM64](../../arrive/evidence/shared-optimization/linux-arm64.json) · [Emulated x86-64](../../arrive/evidence/shared-optimization/x86-emulated.json) · [Wasm](../../arrive/evidence/shared-optimization/wasm.json)

Apple xorshift fell from 1.518 s to 0.980 s, while Rust took 0.149 s. Disassembly shows immediate shifts of 13, 17 and 5 and no shift-failure call in the optimized loop. A count loaded from a mutable cell retains its guard. The direct emitter still loads and stores scalar homes and transfers loop values through scratch slots. This experiment does not isolate the cost of those remaining operations. On Wasm, GCD rose from 0.310 s to 0.603 s. The 5× decision applies separately to each native kernel. [Apple instructions](../../arrive/evidence/shared-optimization/macos-boundaries.json) · [Linux ARM64 instructions](../../arrive/evidence/shared-optimization/linux-boundaries.json) · [x86-64 instructions](../../arrive/evidence/shared-optimization/x86-boundaries.json)

## Behavior and scope

- A checked lowering copy preserves public word IDs, source positions, grouped charges and call polls. Level one inlines scalar subtrees, folds proven results and forwards immutable integer copies. Branch and loop homes remain explicit. Each site has a 64-unit expansion limit and each module a 4,096-unit allowance. Contracts, resource operations and indirect calls retain their normal call paths. Two-result division keeps its arithmetic lowering.
- Native commands at both levels returned the same status, stdout and diagnostic bytes through every tested step of a branching literal call. The controls also cover integer overflow, widened division, invalid shifts, discarded traps, nested depth, project and bundle compiled tests, and rejected flags. A precondition failure through two calls kept byte 27 and caller byte 70. Debug tests reject a corrupted branch, a later definition, duplicated ownership and an altered charge.
- The portable native inventory exercised 91 checked spellings, both quoted record targets (73 and 37), persistent state, contracts, rollback, and worker runs with zero and two permits. The browser inventory passed 184 runs for 71 programs at each level. Its nine pre-existing resource-limit differences between the two Wasm implementations were identical at both levels. Each native target also matched all 42 command-policy observations across levels. [Qualification summary](../../arrive/evidence/shared-optimization/qualification.json) Supplemental command observations cover Buffer (42), record dispatch (73) and worker output (500) on each native route. Their raw times include startup and are outside the four-kernel threshold.
- The downstream bowling project passed 129 checks, including three laws at seed 42. Each scorer corpus run produced eleven exact status/body frames with digest `fd18dbda88f546f6b6a4a858ae01344933e0f9cf9daf51f03312d803a8ea9bc5`. Inputs include 1,703 and 1,704 spaces and a full MiB. A changed reply byte failed verification. The level-zero and level-one median times for a process handling all eleven requests were 4.7/5.2 ms on Apple ARM64, 1.6/1.9 ms in the Linux ARM64 VM and 26.4/26.0 ms under x86-64 emulation. [Qualification evidence](../../arrive/evidence/shared-optimization)
- The optimized Apple worker retained the sibling's division-by-zero diagnostic. Removing its back-edge poll made the negative control time out. Static tests count call, execute and spawn polls on all three native targets at both levels. [Cancellation observations](../../arrive/evidence/shared-optimization/cancellation.json)

The Rust workspace passed 430 tests. Six ignored tests have separate harness entry points. Warning-denying Clippy, formatting, the Python benchmark runner tests, ARRIVE plan validation and strict artifact checks passed. ARRIVE Beacon was unconfigured and this checkout had no rules lock for per-advance attestations. The five local advance records and plan carry the implementation evidence.

## Worked example

In `3 7 swap - drop forty 2 +`, the swap leaves 7 below 3, so subtraction produces 4. The drop discards that result. Calling `forty` spends one step on the call and one on its literal. Level one can materialize 42 with a single physical integer instruction. A budget of eight still fails on the final addition at byte 66 in the lesson file. Nine succeeds. Changing the expected subtraction result to −4 fails the compiled test. [Runnable exercise](../learning/shared-optimization.md) · [Stack trace](../learning/shared-optimization-answers.md)

## Reproduce

Run from the repository root. Substitute the matching direct target on GNU/Linux. The native benchmark exits with status 1 when a kernel misses its threshold and still writes the full result file. The benchmark and acceptance adapters use the local compiler.

```sh
cargo build --release --locked
cargo test --workspace --locked -- --test-threads=1
cargo clippy --workspace --locked --all-targets -- -D warnings
export KFORTH="$PWD/target/release/kforth"
python3 bench/shared_optimization.py arm64-macos-direct --json /tmp/mac-kernels.json
python3 bench/shared_optimization.py wasm-direct --json /tmp/wasm-kernels.json
python3 tests/bench/optimization.py arm64-macos-direct --json /tmp/mac-boundaries.json
KF_TEST_OPT=1 python3 tests/bench/cancellation.py
for level in 0 1; do
  tests/bench/direct_level.py "$level" python3 tests/bench/command_policy.py arm64-macos-direct
  tests/bench/direct_level.py "$level" python3 tests/arm64_macos/parity.py --target arm64-macos-direct
  tests/bench/direct_level.py "$level" python3 tests/arm64_macos/scorer.py ../083-wasm-test --timings "/tmp/scorer-$level.json"
  tests/bench/direct_level.py "$level" python3 tests/hosts.py
done
```

The browser inventory needs Playwright, Chromium and Wasmtime. Set `CHROMIUM` to the local executable if using a system installation. The scorer checkout was at `7d0f1fd`. Kernel executables were built from the production changes at `cce65d9`.

### x86 reference setup

The emulated amd64 Bookworm container ran the x86-64 knotforth compiler, GCC linker and test executable. Its x86 rustc terminated on signal 11 even on a version query. The ARM64 Bookworm compiler cross-built knotforth and its runtime archive using Rust 1.100.1, the x86-64 GNU standard library and `x86_64-linux-gnu-gcc`. For the generated Rust reference, the amd64 container ran Cargo with that same ARM rustc and replaced Cargo's `--target host-tuple` with `--target x86_64-unknown-linux-gnu`. The reference executable was verified as x86-64 ELF. Both direct levels and the reference then executed in the same amd64 environment. Use `--emulated` to label these benchmark runs. A hardware x86-64 host can run the ordinary native commands above directly.
