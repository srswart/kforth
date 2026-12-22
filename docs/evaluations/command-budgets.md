# Command budget qualification

Standalone commands now finish the two-task Mandelbrot workload with checksum **96849353**. The measured threaded runs met the two-worker/inline target of 0.65. Finite execution missed the finite/unlimited target of 1.30. Keep the exact hosted policy and treat finite overhead as an open performance result.

## Choosing a budget

| Entry | Instruction allowance | Task starts |
| --- | --- | --- |
| Rust-native, WASI, Apple and GNU/Linux native-direct commands | Unlimited by default. `build --steps=N` embeds a finite allowance, including zero and the full unsigned 64-bit range. | Unlimited cumulative starts, eight live handles |
| REPL, debugger, playground, test/law, staging and exported Wasm functions | Existing entry-specific policy. Metered hosted submissions use 100,000. A pure export that previously omitted the scheduler can still run longer. | Existing hosted limits, including 64 cumulative starts and eight live handles where tasks are enabled |

File, project and locked bundle builds accept the same option. Finite variants publish under separate output directories. Explicit overrides on module exports and test commands are rejected. Fixed resource and transfer checks keep their existing entry conditions. The native descriptor stores the 64-bit amount, a separate finite tag and a separate services flag. The v2 ABI marker binds the command, embedded archive, probe and kit. Replacing that marker with its predecessor failed at link time and preserved the previous executable's hash. [Publication controls](../../arrive/evidence/command-budgets/publication.json) · [Apple kit manifest](../../arrive/evidence/command-budgets/macos-kit.json)

## Charge sites and concurrency

Every executed checked instruction still costs one logical step. The compiled backends combine consecutive, pure scalar operations into one charge. Control markers, calls, potentially trapping operations and visible effects have their own charge sites. When a scalar group cannot reserve its full cost, native-direct walks its original source sites. With two steps, `1 0 / 99 +` exhausts at division. With three it reaches the zero divisor. A five-operation scalar group with four steps reports the final operation's source byte. The interpreter and debugger charge individually. [Charge plan](../../src/backend/mod.rs) · [Boundary cases](../../tests/bench/command_policy.py)

Finite limits through 100,000 reserve exactly the requested amount. Above that threshold a thread draws credits in batches of 4,096. A larger outstanding request can reserve its entire size. A refill takes only the available balance near the end. Inline work shares the parent account. On return, cancellation or unwind, a worker returns unused credit before yielding its permit. A failed launch acquires no worker credit. With two worker permits, **up to 8,190 unused steps can be held by the other two active accounts**, including a parent parked in a join. A unit charge then fails immediately. Exact accounting of small finite budgets and the bounded early failure for larger budgets are both intentional. In the inline control, 4,097 unit charges caused 4,097 shared reservations with a limit of 100,000, two with 100,001, and zero with unlimited. [Runtime and synchronized tests](../../src/runtime/tasks.rs)

## Measurements

The sequential control calls the same two bands directly. The other measurements use the identical parallel source and a finite allowance of 10,000,000,000 or unlimited. The runner alternates case order and verifies the integer for every warm-up and timed sample. Worker-count comparisons use the same binary. The finite/unlimited column compares inline execution of the parallel program. Times are medians in seconds and include process startup.

| Host and target | Sequential | Unlimited inline | Finite inline | Finite/unlimited | Two/inline unlimited | Two/inline finite |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS ARM64 `native` | 0.192 | 0.486 | 5.316 | 10.928 | 0.491 | 0.515 |
| macOS ARM64 `arm64-macos-direct` | 2.418 | 4.176 | 9.086 | 2.176 | 0.497 | 0.510 |
| macOS ARM64 `wasi` | 0.221 | 0.528 | 9.833 | 18.620 | — | — |
| Linux ARM64 VM `native` | 0.212 | 0.537 | 7.627 | 14.200 | 0.494 | 0.467 |
| Linux ARM64 VM `arm64-linux-direct` | 3.164 | 5.016 | 12.968 | 2.585 | 0.560 | 0.461 |

WASI runs workers inline. The Linux ARM64 runs used a Debian Bookworm Docker VM on the same Apple M5 Max, with 12 visible CPUs and no container CPU quota. Other local qualification jobs overlapped the Linux trials. The host did not reserve exclusive cores. These scaling ratios apply to the recorded runs. The x86-64 command controls and both full Mandelbrot policies passed in an emulated Debian amd64 container. Native x86-64 throughput remains unqualified. [macOS raw trials](../../arrive/evidence/command-budgets/macos.json) · [Linux ARM64 raw trials](../../arrive/evidence/command-budgets/linux-arm64.json) · [Emulated x86-64 checksums](../../arrive/evidence/command-budgets/linux-x86-emulated-mandelbrot.json)

The final macOS series used one warm-up and three timed rounds. Linux used one warm-up and two timed rounds. The earlier two-round macOS run is retained separately. Raw files record the revision, compiler and artifact digests, worker setting, order, checksum and elapsed nanoseconds. The final Mac compiler includes the project guide text committed at `663c228` and the compiler sources at `bfff67d`. [Earlier macOS trials](../../arrive/evidence/command-budgets/macos-initial.json)

## Functional controls

- The command matrix recorded **210** expected outcomes across Rust-native, WASI, Apple ARM64 direct, Linux ARM64 direct and emulated Linux x86-64 direct. The cases cover limits 0, 1, 2³² and 2⁶⁴−1, exact branch and loop boundaries, calls, child work, and project and bundle builds. The suite also rejects malformed or repeated flags, overflow, and overrides on hosted entries. The ninth live job fails. The 65th sequential command start succeeds. [Mac and WASI](../../arrive/evidence/command-budgets/macos-commands.json) · [Linux ARM64](../../arrive/evidence/command-budgets/linux-arm64-commands.json) · [Linux x86-64](../../arrive/evidence/command-budgets/linux-x86-emulated-commands.json)
- The pure export completed a 50,000-iteration loop before and after the change. Both Wasm backends returned 0 for `steps(9999)`, trapped for `one-more(9999)` and recovered on the same instance. The host suite passed 184 browser runs across 71 programs. The Apple direct parity suite exercised all 91 portable spellings. Debugger, staging, test/law and playground suites also passed. [Before and after export observations](../../arrive/evidence/command-budgets/exports.json)
- A deliberately wrong checksum failed the strict runner. Deleting the loop cancellation poll made the compiled worker exceed its deadline. Both correct executables retained the sibling's division-by-zero diagnostic. The runtime tests forced both worker completion orders and checked conservation, returned permits and a fresh submission. [Cancellation observations](../../arrive/evidence/command-budgets/cancellation.json)
- The workspace passed 426 tests and warning-denying Clippy. A prior concurrent run of the model mock-server test hit a local socket read timeout. The full serial rerun passed. The browser qualification now uses keyboard type-ahead for selecting the spinning export and verifies the inline test summaries that the terminal emits when loading fixtures.

## Reproduce

From the repository root on Apple Silicon, with Node, Wasmtime, the supported Rust Wasm targets and Playwright available:

```sh
cargo build --release --locked
export KFORTH="$PWD/target/release/kforth"
python3 tests/bench/command_policy.py native arm64-macos-direct wasi
python3 bench/command_budgets.py --targets native,arm64-macos-direct,wasi --rounds 3 --json /tmp/budgets.json
python3 -m unittest discover -s tests/bench
python3 tests/bench/cancellation.py
cargo test --workspace --locked -- --test-threads=1
cargo clippy --workspace --locked --all-targets -- -D warnings
python3 tests/hosts.py
python3 tests/browser.py
cargo build --locked
python3 tests/arm64_macos/publication.py target/debug/kforth
```

Use the matching direct target on GNU/Linux. The same command matrix runs against the public compiler and linker on x86-64. Set `CHROMIUM` if selecting a locally installed browser. [Runnable lesson](../learning/budget-policy.md) · [Worked answers](../learning/budget-policy-answers.md)
