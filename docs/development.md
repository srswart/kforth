# Working on knotforth

To use the terminal without running Cargo each time, follow the [installer instructions](../README.md#install).

**Learning how the compiler works?** Start with [lessons and practice prompts](learning/README.md). They cover parsing, checked stack effects, ownership, code generation and rollback.

Use stable Rust with Cargo and a native linker. Development on Linux used rustc and Cargo 1.100.1. The compiler uses `serde_json` to read Cargo build messages. Run `cargo fetch --locked` once from this directory before going offline. Generated packages carry their own lockfiles. See [dependency preparation](tech-direction/rust-bindings.md#frozen-packages).

```sh
cargo fetch --locked
cargo build --frozen
cargo run -- --help
cargo run -- check examples/math.kf
cargo test --workspace --locked
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
```

The check and build commands read a UTF-8 root file and optional [explicit library files](#try-modules-and-libraries). The CLI writes diagnostics to stderr and exits with status 1 on errors. Help, successful checks and successful builds exit with status 0.

## Test the installer

Use `python3 tests/installer.py -v` after `cargo fetch --locked`. The tests work outside the checkout in a disposable prefix containing spaces. See [the installation exercise](learning/installation.md).

To build a portable kit for this computer, install the browser target and supply a new output folder.

```sh
rustup target add wasm32-unknown-unknown
python3 dist/package.py target/kit
```

The packager builds and checks the release command, creates the standalone playground, includes the installer, two examples and dependency notices, then installs from the kit with an empty search path. Distribute the entire folder together. The native command targets the build machine's OS and CPU. Both `kforth.html` and `phase-15.html` run across those platforms. Open the latter to compare actual modules compiled from both examples.

## Start a REPL

Run the terminal with `cargo run --locked -- repl`. Try the following lines in order.

```forth
: square ( i32 -- i32 ) dup * ;
3 4 + square
"Hello" string
&mut "!" push
& len
.s
```

Expect `[ 49, String("Hello!"), 6 ]`. Type `help` for commands, or `exit` to leave. The terminal accepts piped lines without prompts. A failed command writes a diagnostic to stderr and the session continues. EOF during unfinished input exits with an error. Use `check` for unattended validation of a file.

### Browser playground

From the repository root, use stable Rust and Python 3.10 or later.

```sh
rustup target add wasm32-unknown-unknown
python3 web/build.py
```

Open `target/kforth.html` in a modern browser that permits local HTML. This single file embeds the interpreter, compiler, JavaScript, styles and icons. To serve the static site over HTTP instead, run the following and visit [localhost on port 3000](http://localhost:3000).

```sh
python3 -m http.server 3000 --bind 127.0.0.1 --directory target/playground
```

Select **Run** or press Ctrl/⌘ + Enter in the editor. The starter leaves `[ 49, String("Hello, kforth!"), 14 ]`. In the console, enter `square` to turn 14 into 196. Use ↑ and ↓ for command history. Click a word for details or press `/` outside a text field to search. The folder and download controls open and save local files. Download edited source before leaving or switching examples.

Each successful editor run starts a fresh session. The console continues that session. The [REPL contract](tech-direction/repl-contract.md) explains commands, continuation, limits and recovery.

### Try the browser compiler

Choose **Examples → Arithmetic**. Press **Compile** or **Ctrl/⌘ + Shift + Enter** to build the current project in memory. The panel reports its revision, Wasm size and export names. **Run** still interprets the source in a fresh session. The starter's interactive expressions are meant for **Run**. Compiling a file requires an eligible export.

Select a diagnostic to focus the offending text. **Loan** and **Expansion** show related locations. Edit attachments via **Libraries → Edit in editor**. Use **← Root** to return. Download each changed file before switching projects. [Lesson 84](learning/phase-17.md#84--which-edit-produced-this-module) walks through a repair and [Lesson 83](learning/phase-17.md) demonstrates the [compiler API](tech-direction/repl-contract.md#browser-compiler).

For [Lesson 85](learning/phase-17.md#85--who-can-stop-a-loop), choose **Examples → Worker isolation**, then **Compile**. Press **Call spin** and use the console while the word loops. Press **Stop** to end just that call. **Call tick** should return 1 and print A, even after a timeout or trap. **Reset build** clears the compiled module and preserves the REPL. Each call starts a fresh instance.

For [Lesson 86](learning/phase-17.md#86--which-program-did-you-download), compile **Arithmetic**, select `calculate`, enter `3` and `4` in order and press **Call**. Expect 49. Use **Download Wasm** to save `main.wasm`. Switch to **Console output**, compile and call `report` to get three lines of text and a separate return value of 7. Edit any file to retire the compiled module. The file bar's download icon saves the visible source. Run `python3 tests/compiler_exports.py` to check argument handling and run the saved bytes in an independent host.

The [worker protocol](tech-direction/repl-contract.md#isolated-compilation-and-calls) requires permission to start local blob workers. Build and call deadlines are 10 and 5 seconds respectively. Use `python3 tests/compiler_workers.py` to check cancellation, traps, stale replies, limits and worker startup failure. Run `python3 tests/compile_editor.py` to exercise the editor offline, including reverse delivery of two builds.

With the browser test dependencies installed, run `python3 tests/compiler_browser.py` to compare both the synchronous and worker paths of the embedded offline compiler with `kforth build --target wasm-direct` on every portable case. This check is also part of `python3 tests/browser.py`.

### Verify the offline compiler

Use `python3 tests/browser.py --compiler-offline` after [installing the host test dependencies](#test-all-three-hosts). It builds both distributions, starts a temporary loopback server and runs four workflows plus five deliberately broken cases. The full `python3 tests/browser.py` run includes the same checks. Each run prints a folder under `target/compiler-offline/` containing the request logs, console traces, compiled results and download hashes. On failure, look for the last step in the case JSON and a screenshot.

[Lesson 87](learning/phase-17.md#87--can-a-working-download-be-wrong) walks through the library repair and console recovery. The [Phase 17 report](evaluations/phase-17.md) explains what the emulated touch run covers and what still requires a device.

### Try the browser controls

Choose **Examples → Click counter**, press **Run** and activate **Add 1** twice. Enter `count @` for 2. Choose **Moving marker** and run it. Press **Next cell**, tap the grid, then try the arrow keys with the grid focused. The menu loads `grid.kf` automatically. Open **Libraries** to inspect the calculation.

See the [browser contract](tech-direction/browser-controls.md) and [lessons 55–58](learning/phase-13.md). After building, run `python3 tests/controls.py` for focused offline Chromium checks or `python3 tests/browser.py` for the full suite.

### Try the stack words

Choose **Examples → Stack words** and press **Run**. Type `.s` in the console. Expect `[ 3, 4, 12, 3 ]`, with the count 3 on top. Enter `2drop` to leave `[ 3, 4 ]` and then `tuck` to get `[ 4, 3, 4 ]`. Enter `see 2over` to read its stack effect. Try the [worked traces](learning/phase-6a.md) or build [stack.kf](../examples/stack.kf) like the math example below. Its `MAIN` and `Stack-Probe` both return 13726.

### Try numbers and flags

Choose **Examples → Numbers and flags** and press **Run**. Expect `[ 2, 5, 255 ]`, representing minutes, seconds and brightness. Enter `9 brightness 10 brightness` to see the light switch off at ten seconds. Try `0 /`, then `.s` to see how a failed division preserves the stack.

The [compiled example](../examples/numbers.kf) packs the three values into 205255. Use `cargo run --locked -- build examples/numbers.kf` and run the printed path. Read the [word table](tech-direction/prototype-contract.md#phase-6b-integers-and-flags) or follow the [worked traces](learning/phase-6b.md).

### Try a conditional

Choose **Examples → Guarded division** and press **Run**. Expect `[ 0, 25, -20 ]`. Enter `see share` to read the code or `3 share` to try another divisor. In a fresh console, compare `0 IF 1 0 / ELSE 7 THEN` with `1 IF 1 0 / ELSE 7 THEN`. The first returns 7. The second reports division by zero and leaves the previous 7 intact.

The [compiled example](../examples/guard.kf) adds the three results and returns 5. Run `cargo run --locked -- check examples/guard.kf`, then `cargo run --locked -- build examples/guard.kf` and execute the printed path. [Lessons 13–16](learning/phase-6c.md) cover the parser, ownership checks, instruction slots and generated Rust.

### Try a loop

Choose **Examples → Loops and sums** and press **Run**. Expect `[ 0, 1, 10 ]`. Enter `3 sum-to` for 6 or `see R@` for the rules on copying a saved value. Try `3 BEGIN` followed by `1- dup 0= UNTIL` on the next line. The console waits for the closing marker before running either line.

The [compiled example](../examples/loops.kf) runs `4 sum-to`. Use `cargo run --locked -- build examples/loops.kf` and run the printed path for 10. Compiled loops have no REPL instruction budget. Keep runaway-loop experiments in the console. [Lessons 17–20](learning/phase-6d.md) trace both stacks, the exit path and a simultaneous move of two images.

### Try console output

Choose **Examples → Console output** and press **Run**. Expect three spaces between A and B on the first line, none on the second and a 7 followed by a space on the third. The stack retains 7. Enter `see spaces` to inspect [the library definition](../src/checker/standard.kf) or try `65 emit 1 0 /` to see how an error cancels output.

Build [the program](../examples/format.kf) with `cargo run --locked -- build examples/format.kf`. Execute the printed path. Capture stdout for the program bytes and stderr for `result: 7`. [Lessons 21–24](learning/phase-6e.md) cover the exact [console behavior](tech-direction/repl-contract.md#program-output) and [Wasm interface](tech-direction/prototype-contract.md#phase-6e-output).

### Try cells and buffers

Choose **Examples → Cells and buffers** and press **Run**. Check the stack for 10 and the storage panel for `1 2 3 4`. Try `data take-buffer &mut 3 42 b! data !` in the console. Repeat with index 4. The byte at index 3 should still be 42. Use `sum @` to inspect the stored sum, which only changes when code writes to it.

Run `cargo test --test storage` and `cargo run --locked -- build examples/storage.kf`. The printed executable returns 10. Read [the storage rules](tech-direction/storage.md) and work through [lessons 25–28](learning/phase-7.md).

### Try defining words

Choose **Examples → Defining words** and press **Run**. The console shows `[ 43, 3 ]`. The stack panel lists 3 first. Search for `add-` in the dictionary, then open both generated entries. Try `see add-42`, `1 ' add-2` and `execute` as separate submissions. The token identifies a word with one integer input and one integer output.

Run `cargo test --test dictionary` and `cargo run --locked -- build examples/dispatch.kf`. The program at the printed path returns 43. The [host suite](../tests/hosts.py) also checks a zero flag with expected result 3. See the [language rules](tech-direction/prototype-contract.md#phase-8-defining-words) and [lessons 29–32](learning/phase-8.md).

### Try an image

Choose **Examples → Image studio** and press **Run**. The four colored squares are an owned `Image`. In the console, enter these lines separately.

```forth
grayscale
& 0 0 red
drop negative
& 0 0 red
```

Expect 77 and then 178. The [complete demo](tech-direction/image-resources.md#the-demonstration) also tests cloning and rollback. **Open image** adds a local PNG or JPEG to the current session. Use the console or the buttons under the preview to edit it. An editor run replaces the whole stack on success.

Compile the [image probe](../examples/image.kf) with `cargo run --locked -- build examples/image.kf`. Run the printed executable to get 178. Only programs using images include the local library source.

## Check a program

Run `check` directly to verify source without invoking Cargo or rustc.

```sh
./target/debug/kforth check examples/math.kf
# Checked examples/math.kf (3 words)

./target/debug/kforth check tests/fixtures/underflow.kf
# tests/fixtures/underflow.kf:2:9: error at `*`: stack underflow in `broken`: need 2, found 1
```

The [math example](../examples/math.kf) declares `square`, `calculate` and `main` in dependency order. The checker verifies the number and types of values each word consumes and returns. You can check a library without defining `main`.

The Rust API `kforth::check(source)` returns a checked module or a diagnostic with a byte span and an optional `borrow_span`. The CLI displays one-based line and character positions. Use `kforth::syntax::parse(source)` to inspect syntax alone.

## Solve a goal offline

Use the Phase 20C binary. From a source checkout on Linux or macOS, run the following in a shell. The temporary directory keeps the new lock away from other programs.

```sh
cargo build --release --locked
kf="$PWD/target/release/kforth"
lab=$(mktemp -d)
cp examples/goal.kf "$lab/goal.kf"
"$kf" solve "$lab/goal.kf" --offline --goal limit
"$kf" check "$lab/goal.kf"
"$kf" test "$lab/goal.kf"
printf '%s\n' 'max min' '>r max r> min' > "$lab/bodies.txt"
"$kf" solve "$lab/goal.kf" --offline --replay "$lab/bodies.txt"
```

The first search finds `>r max r> min` on attempt six. Replay checks each line as a body, rejects `max min` and keeps the second. Supply up to eight lines within 64 KiB. Neither path contacts a provider. Without `--model`, omitting `--offline` also runs locally. Check the displayed diff, evidence counts and SHA-256. A passing answer satisfies the supplied specification within the [documented bounds](tech-direction/prototype-contract.md#goal-words). Add independent tests before relying on it.

Use `--goal module::word` for one entry, or omit selection to solve every goal in declaration order. Standalone files share a sibling `kforth.solve.lock`, keyed by qualified name. Keep unrelated programs in separate directories. Pass the same `--lib FILE` or `--stdlib NAME` on each standalone operation that needs it. For a locked project use `kforth solve --project DIR --offline` and `kforth project inspect DIR`. The project root holds both locks. Package pins in `kforth.lock` are separate. Goal-bearing bundles are unsupported.

Only a successful explicit CLI solve publishes a file. It checks the input snapshot and previous lock again before publication. A malformed lock needs to be restored or moved aside first. Check, test and build revalidate saved bodies, including builds with runtime contracts disabled. The terminal keeps `goals`, `solve limit` and `see limit` in session memory. Existing user words named `goals` or `solve` take priority.

In the playground use **Examples → Goal words → Solve**, then **Run**, **Test** or **Compile**. **Stop** cancels pending work. **Export lock** saves the solution separately. Reopen its source and choose **Import lock** to verify it again. Edits detach the old solution. Browser search and verification need workers. See [Lessons 122–134](learning/phase-20c.md) for failure cases.

## Try a model proposal

`kforth solve` stays local by default. The native CLI adds an explicit `--model` flag for a fallback after enumeration. The browser, editor, interpreter, build and test commands cannot call a provider. `--offline` and `--replay` each conflict with `--model`.

To see the complete request and repair path without a paid service, run `cargo test --locked --test model`. The test uses disposable HTTP servers bound to `127.0.0.1` and synthetic keys. It exercises both formats, a redirect, missing credentials, an escaped key echo, cancellation and eight failed attempts.

### Configure a native provider

The native terminal can generate a declared word with `.ai WORD [PROFILE]`. See the [starter project and model-backed REPL walkthrough](learning/terminal-projects.md) for a runnable configuration.

For OpenAI Chat Completions put these four fields in `kforth.solve.toml` next to the standalone source, or in the root of the selected project.

```toml
provider = "openai"
endpoint = "https://api.openai.com/v1/chat/completions"
model = "gpt-4.1-2025-04-14"
key_env = "OPENAI_API_KEY"
```

Keep the key in your own environment or secret manager. Never put its value in the file, command history or chat. Confirm provider terms, pricing and model access in your account. Set the following **separate pin** in your trusted shell environment. Verify all four fields yourself before setting it. Do not source a script or copy a trust value from an untrusted checkout.

```sh
export KFORTH_MODEL_TRUST='openai https://api.openai.com/v1/chat/completions gpt-4.1-2025-04-14 OPENAI_API_KEY'
kforth solve sample.kf --goal adjust --model
```

Use the [sample goal](learning/phase-20d.md#135--who-can-see-which-examples) in an empty directory. The command can incur charges. The native client first attempts enumeration. Only if that search exhausts can it read the named credential and send a request. A successful response still needs the same seven checks. `kforth test sample.kf` subsequently rechecks the saved word offline. Changing providers does not require changing the source.

To switch between configured services, use named tables in place of the flat file.

```toml
[models.openai]
provider = "openai"
endpoint = "https://api.openai.com/v1/chat/completions"
model = "gpt-4.1"
key_env = "OPENAI_API_KEY"

[models.local]
provider = "openai"
endpoint = "http://127.0.0.1:11434/v1/chat/completions"
model = "qwen3:8b"
key_env = "OLLAMA_API_KEY"

[models.anthropic]
provider = "anthropic"
endpoint = "https://api.anthropic.com/v1/messages"
model = "YOUR_ANTHROPIC_MODEL"
key_env = "ANTHROPIC_API_KEY"
```

Use `kforth solve sample.kf --model local` with the external pin for that exact profile. To approve several profiles in one process, put each complete four-field entry on its own line in the same quoted `KFORTH_MODEL_TRUST` value. [Two-model shell example](learning/terminal-projects.md#trust-two-models-in-one-session). An explicit name takes precedence over `KFORTH_MODEL`. To select a default, set `KFORTH_MODEL=local` and pass bare `--model`. A plain solve or `--offline` continues to enumerate locally even with that variable set. A flat file supports bare `--model` with the variable unset. Missing and unknown names stop the model solve.

For Anthropic Messages use `provider = "anthropic"`, endpoint `https://api.anthropic.com/v1/messages`, an enabled model ID and `key_env = "ANTHROPIC_API_KEY"`. Pin those exact values in the same order. The client sets `anthropic-version: 2023-06-01`. API key variables must use uppercase letters, digits and underscores and end in `_KEY`. Use HTTPS. For a local compatible service only, the client also permits HTTP to the literal IPv4 loopback address with an explicit port. Use a disposable local credential there.

### What leaves the computer

### Inspect a provider before generating

In the directory containing the named tables, `kforth model inspect local` validates the configuration and prints the declared protocol, generation settings and model ID offline. For Ollama, LM Studio, vLLM or a future knotforth-trained model, select the Chat Completions interface exposed by that server. For a gateway or Azure OpenAI v1, pin the exact HTTPS route and model or deployment ID. The OpenAI adapter sends bearer authentication. For Azure, use a deployment supporting bearer authentication and keep the credential in the named environment variable. The Anthropic adapter uses Messages and its version header.

Set `legacy_max_tokens = true` in an OpenAI-compatible profile when its server requires `max_tokens`. Both protocols accept `max_tokens = 48` in the profile to lower the native output cap from 128. Use `omit_temperature = true` when the selected model requires its default. Compatibility also requires one complete text body in the selected response format.

Add `--check-access` to inspect for a bounded, read-only GET of the sibling `/models` route. Set the four-field external pin to that exact **listing URL** for this command. For example, the pin for the local table above is `openai http://127.0.0.1:11434/v1/models qwen3:8b OLLAMA_API_KEY`. For both operations, include a second entry for the completion URL. The listing check verifies that the returned page advertises the exact ID. Some gateways omit discovery or paginate listings. A listing does not establish support for a particular generation parameter. The client honors a trusted process-level `SSL_CERT_FILE` when using a private HTTPS CA.

Each native proposal dispatch emits a JSON record on stderr with the endpoint, requested and reported model, generation settings, SHA-256 of the request, token usage and estimated nanodollars. Capture stderr to retain these records. Optional profile setting `prices = { input_nusd = 2000, output_nusd = 8000 }` illustrates integer nanodollars per token. Supply current rates for the service and account. Missing usage, a missing returned model or unknown cost appears as JSON null. The simple estimate covers reported input and output at the configured rates. Separate cache discounts, surcharges and invoice reconciliation are outside this estimate.

Only the selected model request is sent. This includes a short public primer, goal name, intent, effect, eligible words with effects and available help, public clauses and laws, shown examples, and on repair the prior body and restricted diagnostic. Keep sensitive material out of these fields. Avoid secrets in the examples even when one happens to be withheld. A hidden failure supplies only a stage. Comments and unrelated definitions stay local.

The native invocation allows at most eight dispatched calls across goals, 128 generated tokens per request, 16 KiB per request, 64 KiB of requests total and 64 KiB per reply. Each call has at most 12 seconds within the 30-second solve budget. Redirects, provider errors and incomplete or malformed envelopes stop the operation. There are no automatic HTTP retries. Model proposals stop at the first acceptance. Saved origins record the provider, model ID and accepted prompt digest. Failed publication preserves the old lock. See the [trial design](tech-direction/synthesis-evaluation.md) for the separate pilot limits.

## Run knotforth tests

In a checkout use `cargo run --locked -- test examples/assertions.kf` or install the current command. The interpreter is the default and requires no external runner. The same file works without a `main` or any exported words.

```sh
kforth test examples/assertions.kf
kforth test examples/assertions.kf --target native
kforth test examples/assertions.kf --target wasi
kforth test examples/assertions.kf --target wasm
kforth test examples/assertions.kf --target wasm-direct
```

Expect `15 passed, 0 failed` on each path. Native, WASI and `wasm` use Cargo with frozen dependencies. Install the corresponding Rust targets for WASI and Wasm. Put `wasmtime` on PATH for WASI, and `node` for both Wasm routes. Direct Wasm needs no Cargo. A compiled run needs a writable working directory. Its private harness runs each side in a fresh process with a 10-second execution timeout. Only a guest runtime failure can match `trap`. Missing tools, build failures and timeouts fail the command.

File tests accept the same `--lib` and `--stdlib` inputs as `check`. Project and bundle selection also work with `test`. Failed cases print locations, expected and actual outcomes and the suite totals on standard error. Missing tests and failed runs exit unsuccessfully. Use `check` to check the source without executing assertions. See the [language rules](tech-direction/prototype-contract.md#test-declarations) and [verification report](evaluations/phase-20a.md).

## Replay a law

```sh
kforth test examples/contracts.kf --seed 42
kforth test examples/contracts.kf --target native --seed 42
kforth test examples/contracts.kf --target wasi --seed 42
kforth test examples/contracts.kf --target wasm --seed 42
kforth test examples/contracts.kf --target wasm-direct --seed 42
```

Expect `132 discarded, 124 applicable` and `3 passed, 0 failed`. The two assertions and one law each count once. Keep the whole source, dependencies, generator version and decimal unsigned 64-bit seed. Version 1 defaults to 42. Repeat on a different target with the same seed. The [report](evaluations/phase-20b.md) includes a failing control. Generated cases are batched within the runner’s ten-second process deadline. Each tuple receives fresh guest state. A host timeout fails the run.

Build options apply to ordinary files, projects and bundles. Use `kforth build program.kf --target wasm-direct --contracts=trap` to keep checks. The default `--contracts=off` applies even to public exports. Both modes check every clause statically. Contracts describe programmer obligations. Keep any required validation of external data in the body. A test invocation rejects build flags and always checks contracts.

The playground’s **Test** action runs the current project offline. Use the seed field to replay, or press **Stop** to abandon the worker. The [Zed code action](tech-direction/zed.md#run-tests-and-laws) runs against the latest checked editor snapshot.

## Try tasks and channels

Choose **Examples → Tasks and channels** in the playground and press **Run**. The program leaves 500. Enter `difference`, `ordered` and `sizes` at the prompt. Look for −300, −300 and 34. The last result encodes two text lengths in delivery order. Use **Reset session** to cancel an outstanding request.

```sh
cargo run --locked -- check examples/tasks.kf
cargo run --locked -- build examples/tasks.kf
KFORTH_WORKERS=0 cargo test --test tasks
KFORTH_WORKERS=1 cargo test --test tasks
cargo test --lib overlap_and_select
cargo test --test channels
python3 web/build.py
python3 tests/task_browser.py
```

Run the binary at the path printed by `build`. Set `KFORTH_WORKERS` when running the binary or the terminal REPL. The default and maximum are two native workers per execution. With zero, the parent runs each job inline. The gated Rust test explicitly provisions two slots. The [offline test](../tests/task_browser.py) uses the same Playwright setup as the [host tests](#test-all-three-hosts). See [the executor matrix](tech-direction/safe-concurrency.md#execution-paths) for the limits of the evidence.

## Try the language server

[Lesson 99](learning/phase-20.md#99--what-clears-an-editor-error) replays an editor repair. Run `cargo build --locked` and `python3 examples/lsp.py target/debug/kforth`. The [server guide](tech-direction/language-server.md) covers initialization options. Run `cargo test --locked --test lsp` for subprocess checks and `cargo test --locked --lib tooling::lsp` for controlled cancellation and framing tests.

[Lesson 100](learning/phase-20.md#100--which-word-did-i-call) uses `python3 -B examples/navigation.py target/debug/kforth` to inspect checked calls and a partial edit over the same connection. Run `cargo test --locked --test navigation` for source-level lookup, visibility, ownership and range checks.

## Try the interpreter debugger

[Lesson 101](learning/phase-20.md#101--where-did-the-4-go) uses `cargo run --locked --example debug` to show both stacks. Try `cargo run --locked --example debug -- --step --file examples/guard.kf` for interactive controls. Run `cargo test --locked --test debug` to compare stepping with normal execution. Repeat with `KFORTH_WORKERS=0` and `KFORTH_WORKERS=2` to exercise inline and threaded tasks. The [contract](tech-direction/repl-contract.md#interpreter-debugging) describes the Rust interface and its limits.

[Lesson 102](learning/phase-20.md#102--why-did-this-reference-expire) uses `python3 -B examples/dap.py target/debug/kforth` after `cargo build --locked`. Run `cargo test --locked --test dap` to exercise breakpoints, stepping, source changes and cancellation on real pipes. See the [debug adapter](tech-direction/debug-adapter.md) and [Zed setup](tech-direction/zed.md).

[Lesson 103](learning/phase-20.md#103--why-did-the-debugger-stay-on-line-5) uses `python3 install.py --zed` and the [development extension](../editors/zed/README.md). Run `python3 tests/installer.py -v` to test independent clients against a fresh install. The separately locked extension needs its own `cargo test --locked --manifest-path editors/zed/Cargo.toml`.

[Lesson 98](learning/phase-20.md) follows an unsaved edit through the [workspace](tech-direction/prototype-contract.md#editor-workspace-revisions). Run `cargo run --locked --example workspace` and `cargo test --locked --test tooling`. The workspace API is available in Rust.

## Try modules and libraries

[Lesson 97](learning/phase-19.md#97--what-survives-a-failed-open) uses [locked browser projects](tech-direction/repl-contract.md#locked-browser-projects). `python3 web/build.py` embeds both sample bundles using the Rust encoder. `python3 tests/browser.py` runs the [offline checks](../tests/browser_bundles.py) with fresh CLI bundles, a clean directory, disabled network and actual downloads.

[Lesson 96](learning/phase-19.md#96--which-project-changed) uses the [project CLI](tech-direction/packages.md#locked-projects-in-the-cli). Run `cargo test --locked --test projects` for isolated locks, failed reload and artifact checks. The host suite builds both locked examples on all four targets. The binary kit includes `examples/library`.

[Lesson 95](learning/phase-19.md#95--what-travels-with-a-locked-project) covers [portable bundles](tech-direction/packages.md#portable-offline-bundles). Run `cargo test --locked --test bundles` to exercise the reader after both source directories have been removed. The [example](../examples/bundle.rs) can inspect a bundle without evaluating the caller.

[Lesson 94](learning/phase-19.md#94--can-the-right-answer-hide-a-stale-lock) tests a shared dependency and a stale lock. Run `cargo test --locked --test resolution`. The [lock example](../examples/lock_packages.rs) has separate create, locked and update operations.

[Lesson 93](learning/phase-19.md) separates package names, module imports and public words. Run `cargo test --locked --test packages` and try the [manifest inspector](tech-direction/packages.md). The ordinary CLI still takes explicit `--lib` sources.

[Lesson 92](learning/phase-18.md#92--what-can-the-callback-see) traces a checked fold. Run `cargo test --locked --test algorithms`. Compile **Examples → Sequence sum** and **Examples → Word frequency** in the playground and compare the six exports with the [collection examples](tech-direction/standard-library.md#collection-algorithms).

[Lesson 91](learning/phase-18.md#91--is-zero-a-missing-key) uses [Maps](tech-direction/standard-library.md#ordered-maps) to separate membership from value. Try `cargo test --locked --test maps` and `cargo run --locked -- build examples/map-demo.kf --stdlib maps --target wasm-direct`. In the playground, compile **Examples → Ordered maps** and choose an export to call.

[Lesson 90](learning/phase-18.md#90--who-owns-the-last-label) traces a move through [Sequences](tech-direction/standard-library.md#sequences). Run `cargo test --locked --test sequences` for ownership and recovery. Build `cargo run --locked -- build examples/sequence-demo.kf --stdlib sequences --target wasm-direct` and compare the exports with **Examples → Typed sequences** in the playground.

[Lesson 89](learning/phase-18.md#89--when-is-one-byte-too-few) pairs [Text and Bytes](tech-direction/standard-library.md#text-and-bytes). Run `cargo test --locked --test ranges` to check source preservation, copy costs and rollback. Compile `examples/ranges.kf` with `--stdlib text --stdlib bytes`. Try `prefix-size(1)`, `prefix-size(2)` and `octet(1)` in the playground. Expect a failed call, 2 and 169.

[Lesson 88](learning/phase-18.md) uses the [Numeric standard module](tech-direction/standard-library.md). From the repository root, compare the bundled module with the editable source.

```sh
cargo run --locked -- check examples/clamp.kf --stdlib numeric
cargo run --locked -- build examples/clamp.kf --lib stdlib/numeric.kf --target wasm-direct
cargo test --locked --test libraries numeric_
```

In the playground choose **Examples → Numeric helpers**. Press **Run** for 10, then **Compile** and call `inside(10, 10, 0)` for −1. To check the word inventory, compare `words` in a fresh terminal with `cargo test --locked --lib portable_vocabulary -- --nocapture`.

Open **Examples → Modules and libraries**, inspect **Libraries · 3** and press **Run** for 20. Enter `4 Double::scale 4 Triple::scale` in the console. The two results should be 8 and 12 above the earlier 20. Try the [walkthrough](learning/phase-12.md) and the [language contract](tech-direction/prototype-contract.md#phase-12-modules-and-libraries).

Build the compiler with `cargo build --frozen` after preparing dependencies. From the repository root, run these shell commands.

```sh
d=examples/library
set -- --lib "$d/triple.kf" --lib "$d/double.kf" --lib "$d/base.kf"
target/debug/kforth check "$d/combined.kf" "$@"
for src in "$d/combined.kf" "$d/difference.kf"
do
    app=$(target/debug/kforth build "$src" "$@") && "$app"
done
target/debug/kforth build "$d/combined.kf" --target wasm "$@"
printf 'use: Double\n4 Double::scale\n' | target/debug/kforth repl "$@"
```

The two native programs print 20 and 4. The Wasm build prints an artifact path. The terminal prints `ok` and `[ 8 ]`. You can put the same modules in [one file](../examples/modules.kf) without any `--lib` arguments. Run `cargo test --frozen --test modules --test libraries` for the lookup and graph checks.

## Try records and generic words

Open **Examples → Records and generics** or follow [lessons 41–44](learning/phase-11.md). The [contract](tech-direction/prototype-contract.md#phase-11-records-and-generic-words) describes how field access and specialization affect ownership.

```sh
cargo test --frozen --test records --test generics
cargo build --frozen
for src in examples/records.kf examples/generics.kf
do
    app=$(./target/debug/kforth build "$src") && "$app"
done
```

Expect 37 then 42. Running `kforth check` on `tests/fixtures/bad-record.kf` or `tests/fixtures/bad-generic.kf` should reject an attempt to duplicate an owner.

## Try compile-time programming

Open **Examples → Compile-time code** in the playground or try [the four lessons](learning/phase-10.md) in a terminal. For the [portable program](../examples/metaprogramming.kf) the command result is 42. Browser callers use `calculate(x)` for twice the sum of x and 20.

```sh
cargo test --frozen --test metaprogramming
./target/debug/kforth check examples/metaprogramming.kf
app=$(./target/debug/kforth build examples/metaprogramming.kf)
"$app"
./target/debug/kforth check tests/fixtures/bad-splice.kf
```

The final command should reject the quotation at its closing brace. Follow the [implementation guide](tech-direction/compile-time-programming.md) for staged and runtime behavior.

## Try the Rust checksum binding

Choose **Examples → Checksums** in the playground or enter these lines in either REPL.

```forth
"123456789" string & crc32
swap & len
see crc32
```

The first call returns −873187034 above the owner. The second read gives 9. Try the [checksum example](../examples/checksum.kf) with `./target/debug/kforth build examples/checksum.kf`. Run the printed path for the signed checksum. Compare the [reference bytes and independent answers](learning/phase-9.md#36-could-five-hosts-agree-on-a-wrong-answer). The [crate review](tech-direction/rust-bindings.md) explains how to reproduce the builds offline.

## Try ownership and borrowing

In the [text example](../examples/text.kf), `"Hi"` is static text. The word `string` creates an owned `String`. The call to `greet` moves it into a word that appends `"!"` and returns ownership. Use `clone` for an independent string. Only integers and static text can be copied with `dup`.

```forth
export : message_size ( -- i32 )
    "Hi" string greet
    &mut "?" push
    & len swap drop ;
```

`&mut` leaves the owner on the stack and adds an exclusive reference. `push` appends through that reference and consumes it. The shared borrow `&` can now succeed. `len` consumes the reference and leaves the UTF-8 byte count. Finally `swap drop` destroys the owner, leaving just `4`. See the [stack trace and word table](tech-direction/prototype-contract.md#second-milestone--textkf).

```sh
./target/debug/kforth check examples/text.kf
text=$(./target/debug/kforth build examples/text.kf)
"$text"
# 4

./target/debug/kforth check tests/fixtures/loan-error.kf
# tests/fixtures/loan-error.kf:4:5: error at `drop`: cannot drop a borrowed String
# tests/fixtures/loan-error.kf:2:16: note: shared borrow starts here
```

The [invalid example](../tests/fixtures/loan-error.kf) borrows the same string twice. Dropping one reference leaves the other live. Consume each reference with `len`, `push` or `drop` before moving or destroying its owner. References stay inside the word that created them.

## Build and run the math example

`build` defaults to native. It checks the source, generates Rust, runs Cargo offline in release mode and prints a single artifact path. Run the commands below from the repository root.

```sh
native=$(./target/debug/kforth build examples/math.kf)
"$native"
# 49

rustup target add wasm32-unknown-unknown wasm32-wasip1
wasm=$(./target/debug/kforth build examples/math.kf --target wasm)
wasi=$(./target/debug/kforth build examples/math.kf --target wasi)
wasmtime run "$wasi"
# 49
```

Native and WASI commands require a private `main ( -- i32 )` and print its return value. Browser modules require at least one exported word. To use the browser artifact, pass its bytes to JavaScript as a `Uint8Array` or `ArrayBuffer`.

```js
const { instance } = await WebAssembly.instantiate(bytes, {});
console.log(instance.exports.square(12));      // 144
console.log(instance.exports.calculate(3, 4)); // 49
```

Each Rust-backed build stores its generated `Cargo.toml` and `program.rs` under `target/kforth/<source-id>/<target>/` relative to the current directory. The ID hashes the canonical input path, keeping equally named files apart. Builds for the same input and target share a lock. Use the printed path after a successful exit. Older artifacts may still be on disk after a failure.

The [Rust backend](../src/backend/mod.rs) gives each word an internal numeric name and maps checked values to locals. Addition and multiplication wrap at 32 bits. Browser wrappers use the original export names, excluding runtime symbols such as `memory`, `_start` and names beginning with `__`. The Rust API `kforth::backend::emit` returns the package contents without writing files.

## Direct Wasm

After building or installing knotforth, try `kforth build examples/math.kf --target wasm-direct`. This route writes a validated `program.wasm` directly. The installed CLI needs no external toolchain for this command. Use the same JavaScript calls shown above. Try `examples/numbers.kf` next. Its `signed-pair` export takes two integers and returns the remainder minus the quotient.

Build `examples/guard.kf` with `--target wasm-direct` and call `share(0)`, `share(4)` and `share(-5)`. Expect 0, 25 and −20. [Lesson 71](learning/phase-16.md) compares a skipped division with a trap. Try `kforth build examples/loops.kf --target wasm-direct` next. Calling `exports["sum-to"](4)` returns 10. [Lesson 72](learning/phase-16.md#72--what-survives-one-more-iteration) covers stack transfers and `depth`. Use `--target wasm` for programs outside the [direct subset](tech-direction/prototype-contract.md#direct-wasm-experiment). Read the [measurements and reproduction steps](evaluations/phase-15.md) and [lessons 67–70](learning/phase-15.md).

For [lesson 73](learning/phase-16.md#73--which-word-does-execute-call), build `examples/dispatch.kf` with `--target wasm-direct`. Its only export selects between two generated words. For an imported module try `kforth build examples/position.kf --lib examples/grid.kf --target wasm-direct`. Calling `locate(3,7)` returns 171.

Build `examples/format.kf` with `--target wasm-direct`. The `report` export returns 7 and publishes 12 UTF-8 bytes. [Lesson 74](learning/phase-16.md#74--when-does-output-become-visible) reads the bytes from Node and tests the next call after a trap.

Build `examples/storage.kf` with `--target wasm-direct`. On one instance, call `checksum()`, `first()` and `last()` in order for 10, 1 and 4. In a fresh instance, all four bytes start at zero. [Lesson 75](learning/phase-16.md#75--what-survives-a-failed-write) tests failed calls and recovery.

Build `examples/text.kf` with `--target wasm-direct`. The export `message_size()` returns 4. [Lesson 76](learning/phase-16.md#76--what-moves-when-a-string-grows) follows the owner through `greet` and compares the two Wasm targets at the 4 MiB direct text limit.

Build `examples/records.kf` with `--target wasm-direct`. Expect `pack(3,7)` to return 37 and `score(3,7)` to return 40. [Lesson 77](learning/phase-16.md#77--how-many-stack-items-is-a-record) compares both Wasm targets, including a generic helper and a pair passed through an execution token.

Build `examples/checksum.kf` and `examples/image.kf` with `--target wasm-direct`. Expect `ascii()` to return −873187034 and `image_probe()` to return 178. [Lesson 78](learning/phase-16.md#78--what-crosses-the-binding-boundary) checks the module imports and calls an export again after an invalid pixel read. See the [binding review](tech-direction/rust-bindings.md#direct-wasm-helpers) for dependencies and resource limits.

Build `tests/fixtures/direct-tasks.kf` with `--target wasm-direct`. Expect `total()` to return 500 and `difference()` to return −300. [Lesson 79](learning/phase-16.md#79--when-is-a-task-finished) compares two join orders, a worker trap and a successful retry.

Build `examples/tasks.kf` with `--target wasm-direct` for the complete example. Expect `ordered()` to return −300 and `sizes()` to return 34. [Lesson 80](learning/phase-16.md#80--when-can-a-send-finish) shows when a waiting send can finish, why a premature join traps and how to run another call on the same instance.

For the [Phase 16 comparison](evaluations/phase-16-performance.md), run `node tests/perf/run.mjs --report docs/evaluations/phase-16-comparison.json` from the repository root. [Lesson 82](learning/phase-16.md#82--which-clock-matters) shows when the cost of building a module matters and how to check state across batches.

## Test all three hosts

Install [Wasmtime](https://wasmtime.dev/) on your search path. Use Python 3.10 or newer with Playwright and headless Chromium. The [CI workflow](../.github/workflows/kforth.yml) includes the Linux setup. A local virtual environment can live under the ignored target directory.

```sh
python3 -m venv target/host-env
. target/host-env/bin/activate
python3 -m pip install playwright==1.62.0
python3 -m playwright install chromium
```

Run both the compiled host suite and the interactive suite after setup.

```sh
python3 tests/hosts.py
python3 tests/browser.py
```

Set `CHROMIUM` or `WASMTIME` to choose an executable. The [host suite](../tests/hosts.py) builds the locked release CLI, checks native and WASI commands, and runs every portable browser program on both `wasm` and `wasm-direct`. Direct builds run without Cargo. Both routes must match the specified results, output bytes, traps and state transitions. See the [coverage report and work limits](evaluations/phase-16.md).

When adding a fixture under `examples` or `tests/fixtures`, supply expected calls for every export in `portable_cases()` or `CASES`. Register library dependencies, interactive files and rejection diagnostics in the [inventory](../tests/inventory.json). Run `cargo test --locked --lib portable_vocabulary` to check the vocabulary and [Lesson 81](learning/phase-16.md#81--can-two-compilers-agree-and-still-be-wrong) to explore a misleading result.

The [interactive suite](../tests/browser.py) builds the actual site, opens a temporary loopback server, compares both REPLs with the compiled examples, and exercises the standalone document offline. It logs median edit times and Wasm memory capacity for the [image trial](tech-direction/image-resources.md#local-trial-results).

## Check a model answer

The [Phase 14 scorer](../tests/evaluation/README.md) runs generated knotforth in the existing import-free Wasm interpreter. After the Python setup in that guide, run `python tests/evaluation/score.py` to replay 17 public positive and negative controls. Run `python tests/evaluation/test_score.py` to check ordering, isolation, resource limits and replay integrity. Neither command needs weights or a network connection after setup.

See the [fixed protocol](tech-direction/model-evaluation.md), [trial report](evaluations/phase-14.md) and [lessons 59–62](learning/phase-14.md). The public examples are separate from the private evaluation.

For Phase 14A, try the [worked examples](../tests/evaluation/primer.json) or read [lessons 63–66](learning/phase-14a.md). The [matched trial](tech-direction/model-comparison.md) uses the same Wasm program, records and definition checks as Phase 14. The [runner guide](../tests/evaluation/README.md#phase-14a-matched-comparison) includes commands for validation, generation and offline replay.

## CFUNote

CFUNote attaches context to individual source lines. The [agent instructions](../AGENTS.md) describe when to add notes. If `cfunote` is missing on Linux x86-64 or Arm64, run these commands from the repository root in the current shell. They use the bundled release and verify its checksums.

```sh
mkdir -p target
cfu_dir=$(mktemp -d "$PWD/target/cfunote.XXXXXXXX")
tar -xzf "dist/cfunote-0.1.0-linux-$(uname -m).tar.gz" -C "$cfu_dir" --strip-components=1 &&
  (cd "$cfu_dir" && sha256sum --check SHA256SUMS) &&
  export PATH="$cfu_dir:$PATH"
cfunote status
```

Use `cfunote list src/checker/loans.rs` for one file or `cfunote list --where "advance:ADV-CHECKER-003"` for one advance. A current note still matches its passage. Human affirmation is separate.

Git stores annotations in `refs/notes/cfunote`, which a normal branch checkout does not bring along. The [Phase 1 and 2 import data](../arrive/evidence/ADV-CORE-003.json) records claims against revision `57f31b3`. Treat it as historical evidence. Phase 3 retired its assumption that stack height alone suffices for return checks.

The Phase 3 import data covers [owned strings](../arrive/evidence/ADV-CHECKER-002.json) and [borrowing](../arrive/evidence/ADV-CHECKER-003.json). In a fresh clone without the notes ref, verify each claim and its quoted passage before reconstructing local notes with `cfunote import <file.json> --agent`. Check `cfunote status` afterward. Reconstruction creates new IDs and timestamps and cannot recover later edits, withdrawals or human reviews.

Phase 4 records [execution limits](../arrive/evidence/ADV-RUNTIME-001.json), [source offsets](../arrive/evidence/ADV-REPL-001.json), [Wasm size](../arrive/evidence/ADV-WEB-001.json) and [offline testing](../arrive/evidence/ADV-WEB-002.json). The offset note supersedes the historical link to the old CLI renderer.

Phase 5 records [the picker network check and device coverage](../arrive/evidence/ADV-WEB-004.json).

The [learning advance](../arrive/systems/081-freecast-core/advances/ADV-CORE-004.md) links questions to [observations from compiler experiments](../arrive/evidence/ADV-CORE-004.json). Three notes target compiler and terminal code from `8fdbc1c`. The fourth explains a probe in the new answer key.

Phase 6A links [syntax experiments](../arrive/evidence/ADV-SYNTAX-002.json), [copy and depth checks](../arrive/evidence/ADV-CHECKER-006.json) and [playground observations](../arrive/evidence/ADV-WEB-005.json) to the questions in each advance.

Phase 6B records [signed division experiments](../arrive/evidence/ADV-CHECKER-007.json), [mask and inversion choices](../arrive/evidence/ADV-RUNTIME-003.json), and [playground and timer checks](../arrive/evidence/ADV-WEB-006.json).

Phase 6C covers [marker name migration](../arrive/evidence/ADV-SYNTAX-003.json), [loan identity](../arrive/evidence/ADV-CHECKER-008.json), [skipped work](../arrive/evidence/ADV-RUNTIME-004.json), [nested depth](../arrive/evidence/ADV-BACKEND-003.json) and [division guards](../arrive/evidence/ADV-WEB-007.json).

Phase 6D records [return-stack name collisions](../arrive/evidence/ADV-CHECKER-009.json), [loans at loop exits](../arrive/evidence/ADV-SYNTAX-004.json), [budget and Rust move experiments](../arrive/evidence/ADV-RUNTIME-005.json) and [a counter that passed two sum probes](../arrive/evidence/ADV-WEB-008.json).

Phase 6E records [late rejection and misleading process status](../arrive/evidence/ADV-REPL-004.json), [stale Wasm text and Unicode decoding](../arrive/evidence/ADV-BACKEND-004.json) and [spacing and library size experiments](../arrive/evidence/ADV-CORE-006.json).

Phase 7 covers [typed declarations](../arrive/evidence/ADV-CHECKER-010.json), [buffer cleanup before a trap](../arrive/evidence/ADV-RUNTIME-006.json), [slot lifetime](../arrive/evidence/ADV-REPL-005.json) and [preview and byte-order checks](../arrive/evidence/ADV-WEB-009.json).

Phase 8 records [specialization and expansion limits](../arrive/evidence/ADV-SYNTAX-005.json), [effect identity and dispatch](../arrive/evidence/ADV-CHECKER-011.json), [staging diagnostics](../arrive/evidence/ADV-CORE-007.json) and [dictionary inspection](../arrive/evidence/ADV-WEB-010.json).

Phase 9 records [binding decisions](../arrive/evidence/ADV-BINDINGS-002.json), [frozen resolution](../arrive/evidence/ADV-CORE-008.json), [checksum test discoveries](../arrive/evidence/ADV-BINDINGS-003.json) and [independent checks](../arrive/evidence/ADV-HOSTS-004.json).

Phase 10 records [computed constants](../arrive/evidence/ADV-SYNTAX-006.json), [capture ordering](../arrive/evidence/ADV-CHECKER-012.json), [private helpers](../arrive/evidence/ADV-CORE-009.json), [compiler recipes](../arrive/evidence/ADV-CHECKER-013.json) and [playground checks](../arrive/evidence/ADV-WEB-011.json).

Phase 11 records [record ownership](../arrive/evidence/ADV-CHECKER-014.json) and [generic word specialization](../arrive/evidence/ADV-CHECKER-015.json).

Phase 12 records [namespace observations](../arrive/evidence/ADV-SYNTAX-007.json) and [library loading experiments](../arrive/evidence/ADV-CORE-010.json).

Phase 12A records [worker eligibility](../arrive/evidence/ADV-CHECKER-016.json), [scope limits](../arrive/evidence/ADV-RUNTIME-007.json), [native overlap](../arrive/evidence/ADV-BACKEND-006.json), [browser replay](../arrive/evidence/ADV-WEB-014.json), [channel waits](../arrive/evidence/ADV-RUNTIME-008.json) and [host controls](../arrive/evidence/ADV-HOSTS-008.json).

Phase 13 records [event registration and replay](../arrive/evidence/ADV-WEB-012.json) and [coordinate mapping and independent checks](../arrive/evidence/ADV-WEB-013.json).

Phase 14 records [scorer design and calibration](../arrive/evidence/ADV-HOSTS-005.json) and [trial decisions and observations](../arrive/evidence/ADV-HOSTS-006.json).

Phase 14A records [matched comparisons](../arrive/evidence/ADV-HOSTS-009.json) and [model and lesson observations](../arrive/evidence/ADV-HOSTS-010.json).
