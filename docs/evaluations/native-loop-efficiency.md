# Native loop efficiency

Three of the four frozen kernels now run within 2.50× the same-host Rust-backed command at optimization level one on both ARM64 targets. Mandelbrot crossed the threshold. Xorshift reached the Rust time to within 1%. Sieve still misses the threshold, so level one stays opt-in. These measurements compare production compilers building the same knotforth source. [Technical direction](../tech-direction/native-loop-efficiency.md)

## What changed the timings

Median elapsed milliseconds for a fresh process, rounded to the nearest millisecond. Each column adds one compiler change. “Rust” is knotforth's Rust-backed native target. The last column divides the final and Rust medians before rounding.

| Host | Kernel | Baseline | Signed division | Register copies | Loop placement (final) | Rust | Final / Rust |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS ARM64 | Mandelbrot | 568 | 344 | 343 | 304 | 188 | 1.62 |
| | GCD | 482 | 487 | 408 | 413 | 234 | 1.77 |
| | Xorshift | 183 | 182 | 182 | 137 | 136 | 1.00 |
| | Sieve | 443 | 440 | 442 | 441 | 157 | **2.82** |
| Linux ARM64 | Mandelbrot | 537 | 331 | 331 | 290 | 178 | 1.63 |
| | GCD | 538 | 569 | 445 | 451 | 313 | 1.44 |
| | Xorshift | 181 | 184 | 180 | 136 | 136 | 1.00 |
| | Sieve | 435 | 438 | 438 | 433 | 150 | **2.89** |

- **Mandelbrot.** The ARM64 pixel loop contained five signed divisions. With a proven positive power-of-two divisor, the emitter widens the numerator, corrects rounding for a possibly negative product and shifts. Following the linked calls from the command entry through band, row and pixel shows the division count fall to zero. The pixel loop listing shrank from 91 instructions to 74 after division lowering and to 65 after placement. These are static instruction counts across all paths in the loop.
- **GCD.** The register-copy stage removed four scratch-memory accesses from the inner exchange. Linux ARM64 fell from 569 ms at the preceding stage to 445 ms. The divisor in GCD still comes from the input.
- **Xorshift.** Its three updated values now arrive in their loop-header registers. The ARM64 listing fell from 22 to 18 instructions, eliminating back-edge renames. The first two stages alone gave little change on either host. [Linked ARM64 loops](../../arrive/evidence/native-loop-efficiency/arm-hot.json) · [Linked x86-64 loops](../../arrive/evidence/native-loop-efficiency/x86-hot.json)
- **Sieve.** The repeat with just baseline and candidate gave 466 / 461 ms on macOS and 442 / 446 ms on Linux. Both paired ranges straddled 1.00. This phase establishes no repeatable sieve improvement. The next planned experiment isolates the Buffer marking costs. [macOS repeat](../../arrive/evidence/native-loop-efficiency/macos-sieve-repeat.json) · [Linux repeat](../../arrive/evidence/native-loop-efficiency/linux-sieve-repeat.json)

## Measurement and qualification

The macOS 27.3 host was an Apple M5 Max with 18 logical CPUs. Debian ARM64 ran in a 12-CPU Linux VM on the same laptop. Each host ran six variants in rotated order for six rounds after one verified warmup per variant and workload. Each of its 144 timed runs, 24 warmups and 24 separate peak-RSS processes returned the expected checksum. The harness rejected its deliberately wrong output. The two host timing series ran in sequence on a shared machine without CPU reservation.

Final/baseline ratios over paired trials ranged from 0.53–0.55 for Mandelbrot, 0.80–0.90 for GCD and 0.75–0.84 for xorshift on macOS. The Linux ranges were 0.52–0.54, 0.80–0.89 and 0.72–0.81 respectively. Source, compiler and artifact hashes, per-trial elapsed times, both build timings, sizes, peak RSS and level-zero controls are in the raw records. For example, final xorshift on macOS took 66 ms for both clean and warm publication, linked to 395,600 bytes and used 1,785,856 bytes peak RSS. The Linux build took 47 ms each, linked to 1,932,792 bytes and used 10,084,352 bytes peak RSS. [macOS samples](../../arrive/evidence/native-loop-efficiency/macos.json) · [Linux samples](../../arrive/evidence/native-loop-efficiency/linux-arm64.json)

| Level-one parallel Mandelbrot, ratio of medians | Gate | macOS ARM64 | Linux ARM64 |
| --- | ---: | ---: | ---: |
| Finite / unlimited, zero workers | ≤1.30 | **4.36** | **4.71** |
| Two workers / inline, finite | ≤0.65 | 0.51 | 0.64 |
| Two workers / inline, unlimited | ≤0.65 | 0.53 | 0.50 |

The metering experiment used three measured trials per configuration after warmup. Both worker policies passed the scaling target. Finite charging remains a separate cost from the unlimited sequential kernels. Native x86-64 timing, macOS 13 execution and the previous Wasm GCD finding are still open. [macOS meter samples](../../arrive/evidence/native-loop-efficiency/macos-meter.json) · [Linux meter samples](../../arrive/evidence/native-loop-efficiency/linux-meter.json)

### Correctness and counterexamples

- The 126-case arithmetic table compared simple, scaled and squared quotients with the runtime oracle at both levels on both ARM hosts. A dynamic zero divisor still traps at the original source byte. All three native targets agreed at levels zero and one on exit status, stdout and stderr for 40 command cases and budget boundaries. The two ARM targets also passed the level-one inventory of 91 executed portable spellings. [Quotient table](../../tests/native_quotients.rs) · [Public controls](../../tests/bench/optimization.py)
- The scheduler passed all 256 assignments of four source registers to four destinations. Fourteen interpreted and compiled examples exercised cycles, six pairwise swaps under spill pressure, nested loops, alternate paths and signed rounding. Changing the expected answer for negative quarters to −6 yielded 13 passes and one failure with actual −5. The independent C caller passed all four private-call/branch configurations on each architecture and returned status 2 on the deliberately damaged register restore. [Runnable fixture](../../tests/bench/native-loops.kf) · [C caller](../../tests/bench/native_registers.c)
- Growing a doubling call graph from depth 12 to 20 produced 4,096 through 1,048,576 at both levels on all three targets. The level-one artifact grew by 0 bytes on macOS and 1,520 bytes on each Linux target. The macOS cancellation control reported the sibling's divide-by-zero error with both backends and timed out with their cancellation checks deliberately removed. On emulated Linux x86-64 the baseline and candidate both returned 96849353, 84622840, −10284706 and 2354940 for the four kernels in table order. [Control records](../../arrive/evidence/native-loop-efficiency/)
- The macOS workspace suite passed 435 tests, with seven ignored harness entry points. The staged-runner regression assigns a bad compiler a plausible publication path and checks that only its samples fail. In a real single-directory build the two compiler revisions published different xorshift bytes under exactly the same path and returned the same checksum. Each measured compiler therefore gets its own build directory. [Publication observation](../../arrive/evidence/native-loop-efficiency/publication-control.json) · [Harness regression](../../tests/bench/test_runner.py)

## Reproduce

From the repository root on the target host, use separate release compilers for the four production revisions. The harness revision recorded in the timing files is `aa810e8`. On both ARM hosts the final control/readability changes at `21b96dc` produced identical disassembly to the measured placement compiler for all four frozen level-one commands. Use an absolute temporary directory for the worktrees and staging binaries.

```sh
t=arm64-macos-direct  # arm64-linux-direct on Linux ARM64
w=$(mktemp -d)
for spec in baseline:5b924b3 division:14d877b copies:7f308cc placement:c07f3e6; do
  label=${spec%:*}
  rev=${spec#*:}
  git worktree add --quiet --detach "$w/src-$label" "$rev"
  (cd "$w/src-$label" && cargo build --locked --release --target-dir "$w/build-$label")
  cp "$w/build-$label/release/kforth" "$w/$label"
  git worktree remove "$w/src-$label"
done
export KFORTH="$w/placement"
python3 bench/shared_optimization.py "$t" --rounds 6 --release-gate \
  --stage baseline "$w/baseline" --stage division "$w/division" \
  --stage copies "$w/copies" --json "$w/kernels.json"
```

The kernel command writes its report and exits 1 when a threshold is missed. For the public controls use the current checkout. The register caller requires the host C compiler. Linux disassembly uses GNU binutils.

```sh
cargo build --release --locked
export KFORTH="$PWD/target/release/kforth"
cargo test --locked --workspace -- --test-threads=1
cargo clippy --locked --workspace --all-targets -- -D warnings
python3 -m unittest discover -s tests/bench -p test_runner.py
"$KFORTH" test tests/bench/native-loops.kf
for level in 0 1; do
  "$KFORTH" test tests/bench/native-loops.kf --target "$t" --opt="$level"
done
python3 tests/bench/optimization.py "$t" --json "$w/boundaries.json"
python3 tests/bench/native_registers.py --json "$w/registers.json"
python3 tests/bench/native_growth.py "$t" --json "$w/growth.json"
tests/bench/direct_level.py 1 python3 tests/arm64_macos/parity.py --target "$t"
KF_TEST_OPT=1 python3 tests/bench/cancellation.py
python3 bench/command_budgets.py --targets "$t" --opt 1 --json "$w/meter.json"
```

To inspect the linked Linux GCD back edge, build each compiler's program in a separate directory and disassemble between the symbols saved in the loop listings. For the frozen GCD source the inner loop starts at `L3_28` and stops just before `L3_34`.

```sh
exe=$("$KFORTH" build bench/kf/gcdsum.kf --target "$t" --opt=1)
lo=$(nm -n "$exe" | awk '$3=="L3_28" {print "0x"$1}')
hi=$(nm -n "$exe" | awk '$3=="L3_34" {print "0x"$1}')
objdump -d --start-address="$lo" --stop-address="$hi" "$exe"
```
