# Native-direct GNU/Linux qualification

**ARM64 is ready for opt-in use on the tested Debian 12 userspace. The x86-64 implementation and offline kit passed the same functional and deployment controls under QEMU. Its native-hardware qualification and release decision remain open.** Rust-backed `native` remains the default. Both direct targets use the existing checker, including ownership, loans, staged expansion and specialization.

| Target | Where the commands ran | Public smoke | Executed portable spellings | Downstream scorer | Decision |
| --- | --- | ---: | ---: | --- | --- |
| `arm64-linux-direct` | Native AArch64 Linux VM on Apple M5 Max | 5/5 | 91/91 | 129 assertions and 11 exact frames | Opt in on tested host |
| `x86_64-linux-direct` | x86-64 Debian userspace under QEMU on the same laptop | 5/5 | 91/91 | 129 assertions and 11 exact frames | Experimental pending native x86-64 replay |

## What passed

- **Public commands.** Math printed 49, staged expansion printed 43 and a generated quotation printed 42. The output control put `A\n` on stdout and `result: 7\n` on stderr. Division by zero exited 101 with empty stdout. File, library, standard library, project and locked-bundle inputs passed the integer suite. Selecting the opposite CPU failed before printing a path. [ARM64 command observations](../../arrive/evidence/linux-native-direct/arm64/commands.json) and [Rust reference](../../arrive/evidence/linux-native-direct/arm64/reference.json) · [x86-64 observations](../../arrive/evidence/linux-native-direct/x86_64/commands.json) and [Rust reference](../../arrive/evidence/linux-native-direct/x86_64/reference.json)
- **ABI and checked words.** An independent C caller supplied a context, input and output pointers, depth 10 and a sentinel output of −12345. The emitted word called a helper at a checked alignment, subtracted 3 from depth, called square and returned result 49 with status zero. A preserved register retained its sentinel. Returning the result as status failed the verifier. In the record fixture, checked word 12 quotes words 7 and 8. The two paths returned 73 and 37. Redirecting the second quotation or swapping fields failed the corresponding assertion. [C caller](../../tests/linux_direct/abi.c) · [Call and quotation IDs](../../arrive/evidence/linux-native-direct/checked-ids.tsv)
- **Parity.** Each architecture ran 71 command roots and 604 exported calls plus eight contract calls at both zero and two worker permits. Executed spellings matched every row of the common vocabulary matrix. The worker fixture forced each completion order and checked −300 in both. The negative suite checked 20 frontend rejections and the browser-only UI exclusion. Separate probe controls checked restored state after a trap and rejected malformed input. [Executed words and calls](arm64-vocabulary.md) · [ARM64 counts and matrix identity](../../arrive/evidence/linux-native-direct/arm64/coverage.json) · [x86-64 counts and matrix identity](../../arrive/evidence/linux-native-direct/x86_64/coverage.json) · [ARM64 replay](../../arrive/evidence/linux-native-direct/arm64/parity.log) · [x86-64 replay](../../arrive/evidence/linux-native-direct/x86_64/parity.log)
- **Bowling.** At downstream commit `7d0f1fd`, the checked bodies passed the reference and direct suites, including three laws at seed 42. A test-only export host compared the exact status and payload of eleven requests in sequence. These included a valid 1,719-byte body, a full MiB and successful calls after rejection. Flipping a reply byte with a correct status failed. Both architectures produced frame digest `fd18dbda88f546f6b6a4a858ae01344933e0f9cf9daf51f03312d803a8ea9bc5`. [ARM64 scorer](../../arrive/evidence/linux-native-direct/arm64/scorer.log) · [x86-64 scorer](../../arrive/evidence/linux-native-direct/x86_64/scorer.log)

## Installation and publication

The measured kits were built from `efd17f0` with Rust 1.100.1, GCC 12.2.0 and GNU ld 2.40. Each kit carries a compiler that embeds the archive for its exact GNU target. Application builds use the matching system C compiler, CRT and libc development files. Both built programs with Cargo and rustc unavailable. The installer exercised upgrade, failed verification, previous receipt preservation and removal. Fresh Debian **12.15** slim containers with networking disabled ran the copied CLI and three standalone commands with an empty PATH. Their outputs were 49, 42 and 20. The observed kernel was **6.12.76-linuxkit**, glibc **2.36**. The highest GLIBC symbol version seen was 2.34. The tested userspace floor is Debian 12.15. [ARM64 clean deployment](../../arrive/evidence/linux-native-direct/arm64/debian-slim.log) · [x86-64 clean deployment](../../arrive/evidence/linux-native-direct/x86_64/debian-slim.log)

| Kit | Installed CLI bytes | Embedded archive bytes | Uncompressed kit bytes | Interpreter |
| --- | ---: | ---: | ---: | --- |
| ARM64 | 19,942,448 | 8,789,220 | 28,302,706 | `/lib/ld-linux-aarch64.so.1` |
| x86-64 | 20,551,208 | 8,346,990 | 28,911,465 | `/lib64/ld-linux-x86-64.so.2` |

The inspected ELFs were position-independent, used a read/write stack and contained no RPATH, RUNPATH or text relocations. Both needed libc and libgcc_s. The x86-64 files also named the system loader in NEEDED. The receipts list per-file dependencies, symbol versions and hashes. [ARM64 receipt](../../arrive/evidence/linux-native-direct/arm64/install.json) · [x86-64 receipt](../../arrive/evidence/linux-native-direct/x86_64/install.json)

The build driver writes into an owner-only staging directory before replacing the published file. Missing tools, a foreign archive and an obsolete same-architecture ABI each produced a failure and preserved the prior executable. Killing the build process while its linker was paused left an orphan that eventually produced a private executable returning 33. The published replacement still returned 22. Eight concurrent builds per architecture exposed only complete programs, each checked by execution under its observed contract behavior. An abrupt kill can leave private staging files. [ARM64 publication](../../arrive/evidence/linux-native-direct/arm64/publication.json) · [x86-64 publication](../../arrive/evidence/linux-native-direct/x86_64/publication.json)

## ARM64 performance

Each direct and Rust-backed measurement used the same source, machine and independent oracle. The five clean builds each started in an empty output directory with warm OS caches, then immediately rebuilt the unchanged source. The eleven timed runs per case checked results. The steady-state timer ran inside one process after warm-up. The bowling workload validated the complete reply bytes and excluded HTTP. Peak RSS came from five separate GNU time measurements of twice the batch size, converted from KiB to bytes. The table gives medians. Every individual measurement, workload size and repeat count is retained. [Frozen plan](../../arrive/evidence/linux-native-direct/arm64/plan.json) · [360 raw observations](../../arrive/evidence/linux-native-direct/arm64/samples.json)

| Workload | Target | Clean build ms | Unchanged build ms | Startup ms | Iterations/s | Peak RSS bytes | Executable bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Arithmetic | Rust native | 64.23 | 7.24 | 0.240 | 754,358,162 | 1,474,560 | 468,632 |
| Arithmetic | ARM64 direct | 41.77 | 40.74 | 0.209 | 79,247,970 | 1,331,200 | 1,931,768 |
| Buffer | Rust native | 101.32 | 7.22 | 0.217 | 65,980,911 | 1,474,560 | 468,968 |
| Buffer | ARM64 direct | 40.57 | 40.38 | 0.187 | 32,381,098 | 1,331,200 | 1,933,264 |
| Bowling | Rust native | 243.02 | 7.65 | 0.220 | 535,062 | 1,597,440 | 472,400 |
| Bowling | ARM64 direct | 46.34 | 45.97 | 0.192 | 82,660 | 1,474,560 | 2,040,384 |

Direct compilation reduced clean build time on all three workloads. It repeated the link on unchanged source, while Cargo reused its output. The direct executables occupied more disk space, had lower median peak RSS and sustained lower throughput on this host.

## x86-64 test environment and open gate

Docker's x86-64 emulator ran GCC, the x86-64 knotforth compiler, the generated programs and the compiled Rust test runners. The x86-64 Rust compiler itself exited on SIGSEGV during its version query. An ARM-hosted Rust compiler targeting `x86_64-unknown-linux-gnu` built the x86 kforth/test binaries and generated Rust-reference programs. The x86 knotforth CLI used its local x86-64 GNU C toolchain for every direct application link. Linux x86-64 performance requires physical x86-64 execution. Native integer, public-command and offline-kit acceptance remain open in advances 005, 006 and 012. Advance 014 records the deferral. The two native CI jobs are configured for subsequent runs. [Observed rustc failure](../../arrive/evidence/linux-native-direct/x86_64/emulated-rustc.log) · [CI jobs](../../.github/workflows/kforth.yml)

## Reproduce

On the matching Debian 12 host install the C build toolchain, glibc development files, clang, binutils, Python 3, Git and GNU time. Use the source-build Rust toolchain, the locked dependency cache and sibling scorer checkout at `7d0f1fd`. The following commands select the direct target for the machine. Run the performance command on native hardware.

```sh
case "$(uname -m)" in
  aarch64) target=arm64-linux-direct ;;
  x86_64) target=x86_64-linux-direct ;;
  *) exit 2 ;;
esac
rustup target add wasm32-unknown-unknown
rustup component add rust-docs
cargo fetch --locked
cargo build --locked
out=$(mktemp -d)
python3 tests/linux_direct/commands.py native --observations "$out/reference.json"
python3 tests/linux_direct/commands.py "$target" --observations "$out/commands.json"
cargo run --locked --example checked_native_calls -- tests/fixtures/staged.kf tests/fixtures/quotation.kf tests/fixtures/direct-records.kf
python3 tests/arm64_macos/integer.py -v
python3 tests/arm64_macos/resources.py -v
python3 tests/arm64_macos/parity.py --target "$target"
python3 tests/arm64_macos/scorer.py ../083-wasm-test
python3 tests/installer.py -v
python3 dist/package.py "$out/kit"
python3 tests/arm64_macos/delivery.py "$out/kit" > "$out/install.json"
python3 tests/arm64_macos/publication.py "$out/kit/kforth" > "$out/publication.json"
python3 tests/arm64_macos/performance.py "$out/kit" ../083-wasm-test "$out/measurements"
sh tests/linux_direct/copied.sh prepare "$out/kit" "$out/copied"
cp tests/linux_direct/copied.sh "$out/copied/check.sh"
tar -C "$out/copied" -cf - . | docker run --rm --network none -i debian:12-slim sh -ec 'cd /tmp; tar xf -; sh check.sh check .'
```

The [lesson](../learning/linux-native-direct.md) and [worked answers](../learning/linux-native-direct-answers.md) explain the result slot, hidden depth and guarded shifts. The two CPUs returned −2147483648 for a shift of 31 and exited 101 for a shift of 32. The 14 advance records include 56 refreshed review questions. One new, unaffirmed CFUNote records the relocated dictionary runner issue, and an earlier ARM branch-range note was reanchored. [ARM64 exercise](../../arrive/evidence/linux-native-direct/arm64/shift.log) · [x86-64 exercise](../../arrive/evidence/linux-native-direct/x86_64/shift.log) · [CFUNote import](../../arrive/evidence/ADV-LINUX-011.json)

Formatting, Clippy and all 412 workspace tests passed on the Mac. All 412 passed on native Linux ARM64 as well. The installer suite passed seven cases on each. The existing Apple Silicon integer, vocabulary and publication controls also passed. ARRIVE validated the plan, artifacts and resident gates. It skipped local attestations because the checkout has no ruleset lock.
