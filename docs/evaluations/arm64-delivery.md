# Apple Silicon delivery qualification

**Keep `arm64-macos-direct` opt-in for standalone commands on Apple Silicon. Keep Rust-backed `native` as the default.** The offline kit built and ran commands on this Apple M5 Max with macOS 27.3 (26C60) and SDK 27.3. That is the oldest and only OS tested in this qualification. The emitted Mach-O records a 13.0 deployment target. Qualification on macOS 13 remains open by agreement. To close it, run the offline installation, relocated-command and inspection controls on a Mac running 13 and retain its results. The checked-in CI workflow can exercise another OS when run. This decision uses local observations.

## What ships and what passed

| Phase | Release evidence |
| --- | --- |
| Integer commands | Six integer driver tests passed, including stack operations, nested calls, source failures and publication. The standalone kit example printed 49. [Integer gate](../../arrive/systems/081-freecast-core/advances/ADV-ARM64-003.md) |
| Resources | Six resource driver tests passed. The same downstream scorer passed 129 body checks on each native target and returned all 11 expected status/payload frames on ARM and both Wasm routes. Changing one reply byte failed the verifier. The corpus includes the 1,719-byte padded request and a full MiB. [Scorer evidence](arm64-resources.md) |
| Portable vocabulary | The prior four-target comparison covers 71 command entry points, 604 export calls per applicable configuration, and the native policy for the nine observations where the Wasm routes differ. This phase reran the 71 commands and 604 corpus calls on ARM, plus eight retained-contract observations per worker setting, and observed all 84 portable runtime builtin spellings and seven bindings. Frontend expansions, browser-only UI words and the test export adapter have explicit scope in the [inventory](arm64-vocabulary.md) and [parity report](arm64-parity.md). |
| Delivery | The installed compiler linked math, a borrowed-buffer fixture and a locked project with an empty PATH and unavailable Cargo/rustc. After removing the compiler and its build tree, copies of just the three executables still printed 49, 42 and 20. All were arm64 Mach-O executables with only the system libSystem dependency and passed strict codesign verification. Relocation used a clean directory on this laptop. [Installation and identities](../../arrive/evidence/arm64-delivery/install.json) |

The compiler build creates a release-mode Rust static archive for `aarch64-apple-darwin` with size optimization, fat LTO, abort-on-panic and deployment target 13.0. The kit manifest identifies the compiler digest, archive digest and length, ABI symbol, OS, SDK and included notices. The kit contains the dependency notices, the toolchain's library copyright document and accompanying license texts. Inspect the embedded identity with `kforth build --runtime-info arm64-macos-direct`. An application build uses the local Apple SDK and the embedded archive. A copied program runs independently of the kit. [Runtime build](../../build.rs) · [Kit builder](../../dist/package.py)

## Release safety review

| Boundary | Finding and disposition | Verification |
| --- | --- | --- |
| Checked source and native handles | The shared checker validates effects and loans before lowering. The generated command enters checked words and uses the runtime's owner table and bounds checks. A failed retained-state commit must also discard staged changes. | A moved buffer's release count was zero after the move and exactly one after either explicit drop or failed read and cleanup. The retained-size refusal restored the previous cell and empty buffer slots. [Runtime controls](../../crates/kforth-arm64-runtime/src/lib.rs) |
| SDK and archive | Missing tools and a wrong ABI are build failures. The driver invokes the absolute xcrun path with an argument vector. A call from context initialization forces resolution of the versioned runtime symbol. | With the ABI marker changed in the test archive, the real linker named the missing symbol. With the tool missing, the driver reported a launch failure. Both preserved the previous file and returned no success path. The public CLI missing-SDK control exited 1, wrote a diagnostic and had empty stdout. |
| Link interrupted during replacement | Release blocker addressed. A parent-owned file lock ends when its owner dies. A surviving linker can still write to the pathname it received. Every link now owns a private staging directory. Only the compiler can publish the resulting executable by rename. | Killing the compiler left the previous command returning 11. The next build published 22. The old linker subsequently exited successfully and its staged command returned 33. The published digest and result stayed at the replacement. |
| Concurrent builds | Eight callers rebuilt one canonical input with contracts alternately enabled and disabled. A reader captured bytes through one file descriptor per observation. | Each distinct captured executable passed Mach-O and signature inspection and ran as one complete mode, either returning 42 or reporting the expected postcondition failure. The raw record lists every observed digest. |
| Managed installation | Release blocker addressed. Separate replacement of a command and its receipt could strand a valid installation after interruption. The Mac installer locks publication and writes a transition receipt naming the two owned identities. | A mismatched manifest and a missing SDK under `--verify-arm64` both preserved the previous command and receipt. A valid upgrade replaced both. Recovery accepted either recorded identity and refused an unrelated file. The earlier candidate was a controlled fixture. [Installer controls](../../tests/installer.py) |

These controls assume the user trusts the kit, the local Apple tools and the writable project/prefix. The digest comparison detects accidental mixing of packaged parts. Strict codesign verification here tests the emitted file's signature integrity. Distribution signing and notarization were outside the gate. A forcibly killed compiler may leave its own uncommitted `.link-*` directory, which can be removed when the build directory is idle. Roll back an installed compiler with the previous kit and the same prefix. A failed program rebuild leaves the last successful file in place. [Driver](../../src/driver/build/arm64_macos.rs) · [Process statuses, identities and inspections](../../arrive/evidence/arm64-delivery/publication.json)

## Performance on the M5 Max

The frozen run used knotforth revision `7ebda70`, scorer revision `7d0f1fd`, SDK 27.3 and rustc 1.103.0-nightly (47a8f579a). Both targets received identical source bytes, disabled contracts and zero worker permits. A batch contained two million dependent xorshift steps, 100,000 one-byte buffer allocate/write/read/drop operations, or 64 complete games. For every game the workload checked status 200, reply length and all bytes of `{"score":167,"complete":true}`. A preflight batch of 512 games hit the command's 4 MiB buffer-work limit. Counts were frozen before collecting the reported timings.

Medians are followed by the observed minimum and maximum in parentheses. One arithmetic or buffer operation means one full kernel iteration.

| Workload | Target | Cold build (ms) | Warm build (ms) | Startup (ms) | Steady throughput per second | Peak RSS (MiB) | Executable (bytes) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arithmetic | Rust native | 199.0 (197.8–201.5) | 19.0 (17.8–19.4) | 2.39 (2.07–2.48) | 759.2 M (749.3–761.8) | 1.81 (1.81–1.81) | 437,328 |
| arithmetic | ARM direct | 63.0 (61.3–63.6) | 62.5 (62.1–64.0) | 2.30 (2.12–2.45) | 78.5 M (76.2–83.6) | 1.67 (1.67–1.67) | 395,200 |
| resource | Rust native | 241.8 (241.1–245.8) | 18.4 (17.9–18.7) | 2.45 (2.03–2.83) | 67.1 M (61.0–71.6) | 1.86 (1.86–1.86) | 437,552 |
| resource | ARM direct | 62.4 (61.9–63.0) | 62.4 (61.5–62.5) | 2.39 (2.15–2.62) | 36.0 M (34.6–36.6) | 1.77 (1.77–1.77) | 396,720 |
| bowling | Rust native | 404.1 (401.9–407.9) | 18.8 (18.2–19.7) | 2.18 (1.90–2.45) | 595,583 (566,222–599,301) | 1.89 (1.88–1.91) | 455,824 |
| bowling | ARM direct | 80.2 (79.8–80.8) | 79.8 (79.2–80.8) | 2.19 (2.01–2.42) | 85,324 (85,000–86,553) | 1.80 (1.78–1.80) | 432,224 |

The installed CLI was **16,394,928 bytes**, including its **6,165,656-byte** runtime archive. The complete uncompressed kit was **25,775,288 bytes** including examples, the offline playground and notices. ARM direct won all three cold builds and produced smaller executables. Its warm rebuild repeated the link. Cargo reused the unchanged native build. Startup ranges overlapped. Rust-backed native sustained higher throughput on all three workloads.

Cold and warm values measure a complete build command through the printed executable path. Each of five pairs started in an empty output directory and immediately repeated the same build. OS/tool caches were warm. Startup measures launch through validated output and exit with zero workload iterations. Throughput uses the same emitters with a test-only host that clocks repeated command entries inside one process after warm-up. Each timed entry creates its normal command context and flushes its result. Per sample, the harness ran four arithmetic batches, 32 resource batches or 128 bowling batches. Startup and throughput use 11 interleaved trials. Peak RSS comes from five separate Darwin `time -l` runs with twice the batch size. The executable size is for that shipping two-batch program. The check rejected changed output before accepting timings. These are developer-laptop observations. The bowling figure measures scorer work and byte validation without an HTTP server or network. [Frozen plan and source hashes](../../arrive/evidence/arm64-delivery/plan.json) · [360 raw measurements](../../arrive/evidence/arm64-delivery/samples.json)

## Reproduce locally

Use Apple Silicon, Python 3.10+, the Apple Command Line Tools, a source-building Rust toolchain with the Wasm target and library notices, and the matching sibling scorer checkout. From the knotforth root, use a new output directory for each repetition. The packaging steps need locally available dependencies or initial access to fetch them. The kit installation and application compilation gates run offline.

```sh
git rev-parse HEAD
git -C ../083-wasm-test rev-parse HEAD
rustup target add wasm32-unknown-unknown
rustup component add rust-docs
cargo fetch --locked
out=$(mktemp -d)
python3 dist/package.py "$out/kit"
python3 tests/arm64_macos/delivery.py "$out/kit" > "$out/install.json"
python3 tests/arm64_macos/publication.py "$out/kit/kforth" > "$out/publication.json"
python3 tests/arm64_macos/performance.py "$out/kit" ../083-wasm-test "$out/measurements"
python3 tests/installer.py -v
cargo build --locked
python3 tests/arm64_macos/integer.py -v
python3 tests/arm64_macos/resources.py -v
python3 tests/arm64_macos/scorer.py ../083-wasm-test
python3 tests/arm64_macos/parity.py --target arm64-macos-direct
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
```

The parity driver imports Playwright. See its [environment and full four-route invocation](arm64-parity.md#reproduce). The [installation exercise](../learning/arm64-delivery.md) and [worked answers](../learning/arm64-delivery-answers.md) trace the result of changing a stored byte across an interrupted workflow. The exercise printed 42, 42, 7 and 42 in order.

The three advances contain 12 refreshed Check for Understanding questions. Two agent-authored, unaffirmed CFUNotes preserve the discarded [publication oracle](../../arrive/evidence/ADV-ARM64-014.json) and [timing method](../../arrive/evidence/ADV-ARM64-015.json). The install decisions and OS qualification limits are recorded directly in advance 013 and the kit evidence.

Local verification passed 412 workspace tests, seven installer tests, formatting, Clippy, the ARRIVE plan, strict artifact validation and resident checks. ARRIVE skipped the three attestations because this checkout has no `.arrive/arrive.lock`.
