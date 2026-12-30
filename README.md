# knotforth

knotforth is a Forth-inspired language with checked stack effects, ownership and borrowing. Try a definition in the REPL, check a file, or compile it for your computer, browser WebAssembly or WASI.

The command, file names and environment variables keep the short form: you run `kforth`, lock a project in `kforth.lock` and set `KFORTH_*` variables.

New to stack programming? Work through the [live Foundations notebooks](docs/learning/foundations.md), then build and download a bowling word as WebAssembly.

## Install

**Binary kit.** Open [knotforth builds](https://github.com/srswart/knotforth/actions/workflows/kforth.yml), choose a successful `master` push with installer artifacts, then download the ZIP for your operating system and CPU. Extract the entire archive. Open **`phase-15.html`** for the interactive Wasm comparison or `kforth.html` for the offline REPL. For the terminal, open a shell in the extracted folder. The installer needs Python 3.10 or newer. The bundled command can run `repl`, `check` and `build --target wasm-direct` without Rust.

**Source install.** Download the [master ZIP](https://github.com/srswart/knotforth/archive/refs/heads/master.zip) or clone the repository. Extract it and open the folder containing `install.py` and `Cargo.toml`. Install Python 3.10 or newer, [stable Rust and Cargo](https://rustup.rs/) and a native linker. On macOS, install the Xcode Command Line Tools. On Windows, use the Visual Studio C++ build tools suggested by rustup. The first build fetches the locked dependencies.

From either folder, run the command for your platform.

| Platform | Install | Default location |
| --- | --- | --- |
| Linux or macOS | `python3 install.py` | `~/.local/bin/kforth` |
| Windows PowerShell | `py -3 install.py` | `%LOCALAPPDATA%\kforth\bin\kforth.exe` |

Use a regular user account. The installer verifies the new program and prints the path. Follow its PATH instructions if necessary. It leaves shell startup files and environment settings alone. Keep the installer for updates or removal.

```sh
kforth --version
kforth repl
```

Enter the following lines in the REPL.

```forth
: square ( i32 -- i32 ) dup * ;
3 4 + square
exit
```

The second line leaves `[ 49 ]`. The rightmost value is the top of the stack.

## Start a project

```sh
kforth project init hello
cd hello
kforth test --project .
kforth repl --project .
```

Enter `main` to see `[ 42 ]`. Edit the definition and its assertion in `main.kf`. Inside an existing directory, `kforth init` uses that directory. Both init spellings install the [application guide](docs/llm-guide.md) as `llm-guide.md` beside the project descriptor. Give it to a coding agent along with the caller and your acceptance tests. For command examples try `kforth project init --help` or `kforth repl --help`.

To generate a word in the terminal, declare a goal with a description and example, then run `.ai WORD PROFILE`. The [worked REPL exercise](docs/learning/terminal-projects.md) includes local model configuration and an offline alternative.

## Try a locked project offline

Open `kforth.html`. Select **Libraries → Combined → Done**, review the caller and press **Run** for `[ 20 ]`. Choose **Difference** the same way for `[ 4 ]`. Both samples share one verified set of libraries. Press **Compile** to call the exported word with your own input or download its Wasm module.

To open a local project, select **Libraries**, choose a `.kfb` bundle and an independently trusted `kforth.lock`, then press **Verify and open**. Review the caller before execution. **Save bundle** includes caller edits. Use the [CLI](#run-a-locked-project) to update dependencies. [Lesson 97](docs/learning/phase-19.md#97--what-survives-a-failed-open) tests a round trip and recovery from a damaged file.

## Try the Numeric library

Open `kforth.html` and choose **Examples → Numeric helpers**. **Run** leaves 10 on the stack. **Compile** lets you call `clamp` and `inside` with your own values.

For the terminal, start `kforth repl --stdlib numeric` and enter these lines.

```forth
use: Numeric
11 0 10 clamp
5 10 0 in-range?
```

Expect `[ 10, -1 ]`. Both endpoints count, and either order of bounds works. The kit includes `clamp.kf` and `numeric.kf`. Try `kforth check clamp.kf --stdlib numeric` or select your edited copy with `kforth check clamp.kf --lib numeric.kf`.

## Try Text and Bytes

Open **Examples → Text and bytes** in the playground. Press **Compile** and call `prefix-size(2)` to keep the two bytes of `é`. A prefix of one byte fails. The raw buffer operation `octet(1)` can still read the second byte, 169.

Start `kforth repl --stdlib text --stdlib bytes` and enter these lines.

```forth
use: Text use: Bytes
"é!" string 2 prefix PrefixResult.*
```

The stack holds the original `"é!"` and its prefix `"é"`. The binary kit includes `ranges.kf`, `text.kf` and `bytes.kf`.

### Move a value out of a sequence

Start `kforth repl --stdlib sequences`. The [Sequences module](stdlib/sequences.kf) supplies integer and string collections with a fixed capacity.

```forth
use: Sequences
3 7 int-pair &mut Ints.pop swap & len nip
```

The terminal prints `[ 7, 1 ]`. You removed 7 and one item remains before `nip` drops the sequence. In the playground, choose **Examples → Typed sequences**. **Run** returns 7. **Compile** also lets you call `remaining` and `label-size`. The kit includes `sequence-demo.kf` and `sequences.kf`. See the [word effects and limits](docs/tech-direction/standard-library.md#sequences).

### Look up a value by key

Start `kforth repl --stdlib maps`. The [Maps module](stdlib/maps.kf) supplies `IntMap` and `StringMap`.

```forth
use: Maps
2 IntMap &mut "A" string 3 IntMap.put &mut "B" string 0 IntMap.put
&mut "A" string 7 IntMap.put
& "A" string IntMap.get swap & "B" string IntMap.has? nip
```

The terminal prints `[ 7, -1 ]`. Updating A kept its place. B is present even though its value is zero. Choose **Examples → Ordered maps** in the playground to compile [the demo](examples/map-demo.kf). The kit includes `map-demo.kf` and `maps.kf`. See the [map word effects](docs/tech-direction/standard-library.md#ordered-maps).

### Sum numbers and count words

Start `kforth repl --stdlib sequences --stdlib maps` and enter these lines.

```forth
use: Sequences
use: Maps
3 7 int-pair sum
2 IntMap "café" string tally "茶" string tally "café" string tally
& "café" string IntMap.get nip
```

The final stack is `[ 10, 2 ]`. In the playground choose **Examples → Sequence sum** for a [custom fold](examples/sequence-sum.kf) or **Examples → Word frequency** for a [table of counts](examples/word-frequency.kf). Both examples come with the binary kit. [Lesson 92](docs/learning/phase-18.md#92--what-can-the-callback-see) shows how to supply your own checked step.

## Test a word

Run `kforth test examples/assertions.kf` from a source checkout. Expect `15 passed, 0 failed`. You can also enter a declaration directly into the terminal or browser console.

```forth
: square ( i32 -- i32 ) dup * ;
test: squares T{ 7 square -> 49 }T T{ 1 0 / -> trap }T ;
```

Each side starts with empty stacks. Tests discard changes to the running session. See the [five runners](docs/development.md#run-knotforth-tests) and [Lessons 104–110](docs/learning/phase-20a.md).

## Check a contract

Try `kforth test examples/contracts.kf --seed 42`. The [sample](examples/contracts.kf) has two fixed assertions and one generated law. In the offline playground choose **Examples → Contracts and laws → Test**. Replace `max` with `min` and follow the failing guarantee to its caller.

The interpreter and tests always check contracts. Builds check syntax, ownership and purity, then omit the runtime checks unless you add `--contracts=trap`. See [Lessons 111–121](docs/learning/phase-20b.md).

## Solve a goal

In the offline playground choose **Examples → Goal words → Solve → Run**. The result is 10. To try the same search in a terminal, copy [goal.kf](examples/goal.kf) into an empty directory and run `kforth solve goal.kf --offline` there. Check the saved answer with `kforth test goal.kf`.

[How the solver works](docs/learning/phase-20c.md) · [Replay a proposal](docs/development.md#solve-a-goal-offline) · [Verification results](docs/evaluations/phase-20c.md)

The native CLI can also [request a proposal from a trusted model](docs/development.md#try-a-model-proposal) after enumeration exhausts. This requires explicit opt-in. [Lessons 135–139](docs/learning/phase-20d.md) explain the checks and [pilot results](docs/evaluations/phase-20d.md).

## Use a file

In the binary kit, try `kforth check math.kf`. In a source checkout use `kforth check examples/math.kf`. Replace `math.kf` with the path to your own program as needed.

```sh
kforth build math.kf
```

Run the executable at the printed path to get `49`. Run builds from a writable project folder. The native, `wasm` and `wasi` targets require stable Rust, Cargo and the appropriate linker. For programs using the CRC binding, first run `cargo fetch --locked` from a matching knotforth source checkout to populate Cargo's offline cache.

For Rust-backed WebAssembly builds install the requested targets once.

```sh
rustup target add wasm32-unknown-unknown wasm32-wasip1
kforth build math.kf --target wasm
kforth build math.kf --target wasi
```

## Run a locked project

From a source checkout or the extracted binary kit, use the installed `kforth` command. From a checkout you can also substitute `cargo run --quiet --locked --` for `kforth`.

```sh
kforth project inspect examples/library
kforth check --project examples/library
kforth build --project examples/library --target wasm-direct
kforth repl --project examples/library
```

Enter `main` to get `[ 20 ]`. Try `clear` and then `4 combined`. Use `.reload` to reopen the project from disk and `exit` to leave. The direct Wasm build, terminal and checker work offline with the installed binary.

To move this project, choose a fresh output name and keep a separate trusted copy of the lock. Review the caller before running it.

```sh
kforth project bundle examples/library combined.kfb
kforth check --bundle combined.kfb --lock examples/library/kforth.lock
```

[Lesson 96](docs/learning/phase-19.md#96--which-project-changed) builds a second consumer. The [command guide](docs/tech-direction/packages.md#locked-projects-in-the-cli) covers initialization, adding dependencies, locking and updating.

## Inspect a source package

From a source checkout, inspect the three [library manifests](docs/tech-direction/packages.md) together.

```sh
cargo run --locked --example inspect_package -- examples/library/base.kfp examples/library/double.kfp examples/library/triple.kfp
```

Look for `scale-double 1.0.0` and `public Double from double.kf`. The package name identifies the dependency. In knotforth, write `use: Double` and `4 Double::scale` to get 8. The inspector checks the files you supply. [Lesson 93](docs/learning/phase-19.md) shows how to run them with the existing `--lib` option.

### Verify a package lock

From a checkout, check the [example lock](examples/library/kforth.lock) against the local manifests and sources.

```sh
cargo run --locked --example lock_packages -- locked examples/library/kforth.lock scale-double,scale-triple examples/library/base.kfp examples/library/double.kfp examples/library/triple.kfp
```

Expect one `package scale-base` and two `requires scale-base` lines. Both consumers use the same version. [Lesson 94](docs/learning/phase-19.md#94--can-the-right-answer-hide-a-stale-lock) shows how to detect a source edit even when the answer stays 20. The installed compiler also accepts explicit `--lib` files outside project mode.

### Take the project offline

From the checkout root, pack the program and its locked libraries into a new file. Use an unused output name for each run.

```sh
cargo run --quiet --locked --example bundle -- pack examples/library/kforth.lock examples/library/combined.kf combined.kfb scale-double,scale-triple examples/library/base.kfp examples/library/double.kfp examples/library/triple.kfp
cargo run --quiet --locked --example bundle -- inspect examples/library/kforth.lock combined.kfb
```

The [example](examples/bundle.rs) lists Base, Double and Triple at 1.0.0 without running the program. A built inspector needs only the bundle and an independently trusted copy of the lock. Review the caller separately before execution. [Lesson 95](docs/learning/phase-19.md#95--what-travels-with-a-locked-project) shows what happens if one byte changes.

## Build a direct Apple Silicon command

On Apple Silicon, run these commands in the extracted Mac kit with the Xcode Command Line Tools installed. The kit includes the matching runtime and builds applications offline.

```sh
python3 install.py --verify-arm64 --prefix "$PWD/tools"
tools/bin/kforth build --runtime-info arm64-macos-direct
exe=$(tools/bin/kforth build math.kf --target arm64-macos-direct) && "$exe"
```

The executable prints 49 and can be copied and run on its own. From a checkout, use `examples/math.kf` as the input. The kit and generated programs passed on macOS 27.3. The linker targets 13.0 and execution on that release is still open. [Offline installation and performance results](docs/evaluations/arm64-delivery.md)

The same target supports checked records and collections, runtime-selected words, portable image and checksum bindings, and native workers and channels. Add `--contracts=trap` to a build to enforce contracts. Run assertions and seeded laws with `kforth test --project . --target arm64-macos-direct`. [Worked exercise](docs/learning/arm64-parity.md) · [Qualification results](docs/evaluations/arm64-parity.md)

## Build a direct GNU/Linux command

In the matching 64-bit GNU/Linux kit, use the system C compiler, assembler, linker and glibc development files. The installer can build and run a small owned-buffer command before it replaces the installed compiler.

```sh
python3 install.py --verify-linux-direct --prefix "$PWD/tools"
case "$(uname -m)" in
  aarch64) target=arm64-linux-direct ;;
  x86_64)  target=x86_64-linux-direct ;;
esac
tools/bin/kforth build --runtime-info "$target"
exe=$(tools/bin/kforth build math.kf --target "$target") && "$exe"
```

The command prints 49. From a checkout, use `examples/math.kf`. Both targets also support `kforth test --project . --target TARGET --seed 42`. See the [Linux qualification report](docs/evaluations/linux-native-direct.md) for the tested userspace, loader dependencies and qualification status of each architecture.

## Try direct WebAssembly generation

A Wasm backend turns checked knotforth code into a `.wasm` file. The `wasm` route generates Rust and runs Cargo. The `wasm-direct` route writes the module inside knotforth with no external compiler. Both can run locally in a browser or Node. Neither requires a cloud service.

Open `phase-15.html` in a recent [binary kit](https://github.com/srswart/knotforth/actions/workflows/kforth.yml). Change the inputs or select **Signed division** and **Zero divisor**. Both modules run locally in the browser.

To build your own module, run these commands in the kit folder. Use `examples/math.kf` in a source checkout.

```sh
kforth build math.kf --target wasm-direct
```

The command prints the path to an import-free Wasm module. This experimental route supports integer programs with branches, loops, `depth`, modules, generated words, concrete generic calls, typed execution tokens, cells, owned buffers, strings and nested records. Each call allows 4 MiB of text work and 8 KiB of UTF-8 output. The seven reviewed bindings include `crc32` and six image words. Try `examples/checksum.kf` or `examples/image.kf`. Scoped tasks and capacity-one channels run on one thread. Try `kforth build examples/tasks.kf --target wasm-direct`. See the [six-program comparison and target decision](docs/evaluations/phase-16-performance.md).

## Update or remove

- Run the installer again from a newer kit or updated checkout to upgrade. Use `--prefix "path to my tools"` to select a different location. The command goes in its `bin` subdirectory. Use the same prefix for updates and removal.
- For an offline source install, run `cargo fetch --locked` once while connected, then `python3 install.py --offline`. Binary kits already install offline.
- To uninstall, run `python3 install.py --uninstall` or `py -3 install.py --uninstall`. The installer removes the matching command and its `.kforth.sha256` receipt. If either file has changed or is a symbolic link, inspect it first or choose a different prefix. Your programs and build outputs stay in place.

## Check an unsaved edit

From a source checkout, run `cargo run --locked --example workspace`. The [example](examples/workspace.rs) checks an unsaved borrow error, repairs it and discards a late report. [Lesson 98](docs/learning/phase-20.md) explains why the terminal and editor can show different columns for the same `&`.

For live diagnostics, hover, completion and go-to-definition, configure a Language Server Protocol client to start `kforth lsp` over standard input and output. Run `python3 examples/lsp.py target/debug/kforth` after `cargo build --locked` to try the [recorded repair](docs/learning/phase-20.md#99--what-clears-an-editor-error). The [server guide](docs/tech-direction/language-server.md) covers document versions, dependencies and cancellation.

Try `python3 -B examples/navigation.py target/debug/kforth` to follow two calls named `scale` to different files, compare ownership at two uses of `keep` and complete an unsaved name. [Lesson 100](docs/learning/phase-20.md#100--which-word-did-i-call) walks through the replies.

## Step through a program

From a checkout, try the [terminal debugger example](examples/debug.rs). It shows the next word, remaining budget and both stacks. Use Enter to step into a call, `over` to cross it, `out` to return, `continue` to run or `abort` to discard the candidate.

```sh
cargo run --locked --example debug
cargo run --locked --example debug -- --step --file examples/guard.kf
```

[Lesson 101](docs/learning/phase-20.md#101--where-did-the-4-go) traces a saved integer, a temporary loan and an aborted write. The [interpreter API](docs/tech-direction/repl-contract.md#interpreter-debugging) also works from a Rust host.

To try an editor connection, run `cargo build --locked` and `python3 -B examples/dap.py target/debug/kforth`. The [example client](examples/dap.py) launches `kforth dap`, stops at `share` three times and checks the result. See [Lesson 102](docs/learning/phase-20.md#102--why-did-this-reference-expire) and the [debug adapter guide](docs/tech-direction/debug-adapter.md).

**Using Zed?** Run `python3 install.py --zed` from a source checkout. In Zed, choose **Install Dev Extension** and select `editors/zed`. Open the repository root, try [loan.kf](examples/zed/loan.kf) and follow the [walkthrough](docs/tech-direction/zed.md) to repair a borrow, jump to a definition and inspect both stacks.

## Learn more

Explore the [learning guide](https://github.com/srswart/knotforth/blob/master/docs/learning/README.md), [development instructions](https://github.com/srswart/knotforth/blob/master/docs/development.md) and [roadmap](https://github.com/srswart/knotforth/blob/master/docs/roadmap.md).

## Review a project in the terminal

Run `kforth cockpit --project .` to browse words, find pending goals, trace an example and compare a replacement body before saving. Try the [bowling walkthrough](docs/learning/cockpit.md).
