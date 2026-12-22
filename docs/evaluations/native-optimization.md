# Native code generation and release decisions

**Keep level zero as the default on all four direct targets.** Native level one passes the behavioral and ABI controls. On the two ARM64 hosts it brings GCD and xorshift within the release ceiling, while Mandelbrot, sieve and finite metering still miss their targets. Linux x86-64 needs hardware timing. Wasm GCD takes 1.81 times as long at level one as at level zero. Users can select either lowering with `--opt=0` or `--opt=1` on direct builds and compiled tests.

## Four-kernel comparison

Each cell is median level-one wall time divided by the median for the matched Rust-backed executable. A smaller ratio is faster. The native release ceiling is **2.50 for each kernel**. The Wasm row compares both modules in the same Node engine. The measured production revision was `61f70e3`.

| Host and raw evidence | Mandelbrot | GCD sum | Xorshift | Sieve | Release decision |
| --- | ---: | ---: | ---: | ---: | --- |
| [Apple ARM64, macOS 27.3](../../arrive/evidence/native-optimization/macos.json) | 2.97 | 2.10 | 1.40 | 2.87 | Retain zero. Two kernels exceed the ceiling. |
| [Linux ARM64, Debian VM](../../arrive/evidence/native-optimization/linux-arm64.json) | 3.11 | 1.70 | 1.28 | 3.09 | Retain zero. Two kernels exceed the ceiling. |
| [Linux x86-64, emulated Debian](../../arrive/evidence/native-optimization/x86-emulated.json) | 5.30 | 1.77 | 2.87 | 3.47 | Retain zero. ABI qualified under emulation. Hardware throughput is open. |
| [Direct Wasm, Node](../../arrive/evidence/native-optimization/wasm.json) | 0.69 | 1.24 | 1.40 | 0.43 | Retain zero. GCD regressed against its own level-zero build. |

The four expected outputs, in table order, were 96849353, 84622840, −10284706 and 2354940. All 144 timed runs and all 48 separate peak-memory runs matched. Each benchmark also rejected a deliberately wrong checksum. The files contain compiler and artifact digests, source hashes, clean and warm builds, individual times and paired ratios. Three interleaved rounds ran on a shared laptop with other qualification jobs active. The Mac reported 18 CPUs and the Docker VM reported 12. No cores were reserved. These are measurements of these environments.

Xorshift shows what changed in the generated code. On the Mac, level zero took 1,506 ms, level one 203 ms and the Rust reference 145 ms. The three paired level-one/reference ratios ranged from 1.35 to 1.40. Xorshift's known shifts and XORs can now read and write allocated registers directly. An earlier allocator build still copied operands through scratch registers and took 535 ms in a separate run. Linux ARM64 recorded 200 ms at level one. [Earlier run](../../arrive/evidence/native-optimization/before-register-operands.txt) · [Arithmetic emission](../../src/backend/arm64_macos/registers.rs)

| Level-one xorshift | Clean build (ms) | Warm build (ms) | Artifact (bytes) | Peak process RSS (MiB) |
| --- | ---: | ---: | ---: | ---: |
| Apple ARM64 | 70.7 | 69.4 | 395,600 | 1.70 |
| Linux ARM64 | 58.5 | 57.6 | 1,932,792 | 9.70 |
| Linux x86-64, emulated | 943.4 | 947.2 | 1,874,272 | 27.67 |
| Direct Wasm, including Node in RSS | 4.0 | 3.9 | 411 | 46.47 |

The doubling-call-tree control compiled depths 12, 16 and 20 from fresh directories and executed each at both levels. Results grew from 4,096 to 1,048,576. Over that range the level-one linked image held at 395,648 bytes on the Mac and grew by 1,520 bytes on each Linux ISA. The optimizer unit test independently checks the inlining allowance inside the module, where linker alignment cannot hide growth. [Mac samples](../../arrive/evidence/native-optimization/macos-growth.json) · [Linux ARM64](../../arrive/evidence/native-optimization/linux-growth.json) · [Linux x86-64](../../arrive/evidence/native-optimization/x86-growth.json)

## Metering and workers

These medians compare the same two-task Mandelbrot source and checksum. Metering uses zero permits for both policies and a finite allowance of ten billion. Scaling compares two permits with zero under the same policy. Warmup is excluded.

| Host | Finite / unlimited (≤1.30) | Two / zero, finite (≤0.65) | Two / zero, unlimited (≤0.65) |
| --- | ---: | ---: | ---: |
| [Apple ARM64](../../arrive/evidence/native-optimization/macos-meter.json) | 4.26 | 0.51 | 0.52 |
| [Linux ARM64 VM](../../arrive/evidence/native-optimization/linux-meter.json) | 4.41 | 0.56 | 0.53 |

Both hosts met the worker gate and missed the metering gate. Native x86 scheduling and timing require a matching host. A separate cancellation control retained the sibling's division-by-zero diagnostic. Removing the polling control caused the faulty variant to time out. [Cancellation results](../../arrive/evidence/native-optimization/cancellation.json)

## ABI, behavior and delivery

- **Register lifetime.** Level one assigns checked i32 values to x19–x28 or RBX and R12–R15. An input kept on the return stack stays live across every trip through a loop. A twelve-input fixture forces frame spills. The independent C caller verifies the full register width, hidden depth and return slot on success and failure. Removing the first restore returned exit 2 on every target. [Mach-O prologue](../../arrive/evidence/native-optimization/macos-pressure.s) · [ARM ELF](../../arrive/evidence/native-optimization/linux-pressure.s) · [x86 ELF](../../arrive/evidence/native-optimization/x86-pressure.s)
- **Calls and branches.** Private scalar entries accept up to two i32 inputs and one i32 output. Context and depth stay in x0/w3 or RDI/ECX. Arguments use w4/w5 or R8D/R9D. Status returns in w0/EAX and a successful result in w1/EDX. The private entry has no stack arguments. Callers treat volatile registers and condition flags as clobbered. Both sides preserve the platform callee-saved set and 16-byte call alignment. A public adapter preserves the versioned result-slot interface. Wider calls, workers, quoted calls and probes retain the memory entry. A comparison with one adjacent branch use can branch directly. A reused flag still produces −1 or 0. Four independent combinations of the two switches passed the C caller, including both comparison outcomes, a nested trap and memory/register calls in both directions. [Apple](../../arrive/evidence/native-optimization/macos-registers.json) · [Linux ARM64](../../arrive/evidence/native-optimization/linux-registers.json) · [Linux x86-64](../../arrive/evidence/native-optimization/x86-registers.json)
- **Observable behavior.** At both levels each native target passed the 91-spelling portable inventory and matched all 42 command-policy observations, including malformed and oversized budgets. Differential controls checked source offsets, finite stops, invalid shifts, contracts, rollback, ownership, project and locked-bundle tests. Worker controls exercised inline and two-permit execution. The downstream bowling project at `7d0f1fd` passed 129 checks per run. Eleven status/body frames, including padded and one-MiB requests, produced the same digest on every native target. A changed reply byte failed verification. Level-zero/one median process times for the eleven frames were 4.4/3.7 ms on Mac, 1.2/1.6 ms on Linux ARM64 and 24.4/25.0 ms on emulated x86-64. [Qualification summary](../../arrive/evidence/native-optimization/qualification.json) · [Boundary controls](../../tests/bench/optimization.py)
- **Wasm.** Chromium passed 184 runs across 71 programs at each level. The same nine previously recorded target-limit differences were present at both levels. The six-workload Wasm performance suite passed its input and module-integrity controls at each level, with seven paired rounds per workload. Local Node results cover execution and startup. The browser runs cover behavior. [Level zero](../../arrive/evidence/native-optimization/wasm-suite-0.json) · [Level one](../../arrive/evidence/native-optimization/wasm-suite-1.json)
- **Publication and installation.** Failed links, a killed compiler, an orphaned linker, simultaneous builders, missing tools and ABI mismatches exercised publication and preservation of the previous executable. The corrected race control checks each contract mode at its own destination. A freshly packaged Mac kit and locally restaged Linux kits containing the measured compilers and matching runtime manifests passed offline verification and installed-command checks. Copied optimized math, Buffer and project commands returned 49, 42 and 20 with an empty PATH in clean Debian 12.15 containers (glibc 2.36). The signed Mach-O declares a 13.0 minimum and ran on 27.3. Execution on macOS 13 remains open. [Mac publication](../../arrive/evidence/native-optimization/macos-publication.json) · [Linux ARM64 deployment](../../arrive/evidence/native-optimization/linux-floor.txt) · [Linux x86-64 deployment](../../arrive/evidence/native-optimization/x86-floor.txt)

The Rust workspace passed 431 tests with seven harness-only tests ignored by the ordinary runner. Warning-denying Clippy, formatting, the benchmark runner tests, ARRIVE plan validation and strict artifact checks passed. The checkout has no ARRIVE lock for per-advance attestations, and Beacon is unconfigured. The four local advance records carry the release decisions.

## Reproduce

From the repository root, choose the target matching the host. The native kernel gate writes its JSON and exits 1 when a measured kernel misses the ceiling. The amd64 Docker observations used an x86-64 executable and Rust-backed reference in the same emulated environment, with the [cross-build setup from the intermediate gate](shared-optimization.md#x86-reference-setup). Add `--emulated` for that case.

```sh
cargo build --release --locked
cargo test --workspace --locked -- --test-threads=1
cargo clippy --workspace --locked --all-targets -- -D warnings
export KFORTH="$PWD/target/release/kforth"
target=arm64-macos-direct
python3 bench/shared_optimization.py "$target" --release-gate --json /tmp/native-kernels.json
python3 bench/command_budgets.py --targets "$target" --opt 1 --json /tmp/native-meter.json
python3 tests/bench/native_registers.py --json /tmp/native-registers.json
python3 tests/bench/native_growth.py "$target" --json /tmp/native-growth.json
python3 tests/bench/optimization.py "$target" --json /tmp/native-boundaries.json
KF_TEST_OPT=1 python3 tests/bench/cancellation.py
for level in 0 1; do
  tests/bench/direct_level.py "$level" python3 tests/bench/command_policy.py "$target"
  tests/bench/direct_level.py "$level" python3 tests/arm64_macos/parity.py --target "$target"
  tests/bench/direct_level.py "$level" python3 tests/arm64_macos/scorer.py ../083-wasm-test --timings "/tmp/scorer-$level.json"
done
KF_TEST_OPT=1 python3 tests/arm64_macos/publication.py "$KFORTH"
kit=$(mktemp -d)/kit
python3 dist/package.py "$kit"
KF_TEST_OPT=1 python3 tests/arm64_macos/delivery.py "$kit"
```

For the browser inventory, provision Playwright, Chromium and Wasmtime. Set `CHROMIUM` to the browser executable when using a system installation. Run the full Wasm benchmark in a clean tracked checkout with the measured release compiler. The suite records the harness wrapper digest when invoked through the level selector. The four-kernel records contain the release compiler's own digest.

```sh
python3 bench/shared_optimization.py wasm-direct --release-gate --json /tmp/wasm-kernels.json
for level in 0 1; do
  tests/bench/direct_level.py "$level" python3 tests/hosts.py
  tests/bench/direct_level.py "$level" node tests/perf/run.mjs --full > "/tmp/wasm-$level.json"
  node tests/perf/run.mjs --report "/tmp/wasm-$level.json"
done
```

[Worked native call and counterexample](../learning/native-optimization.md) · [Release evidence directory](../../arrive/evidence/native-optimization) · [Previous shared stage](shared-optimization.md)
