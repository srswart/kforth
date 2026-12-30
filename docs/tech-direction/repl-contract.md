# knotforth v0.12.0 interactive sessions

[Run the playground or terminal](../development.md#start-a-repl) · [Language rules](prototype-contract.md#source-and-stack-rules)

The compiler and interpreter share the parser, type checker, borrow checker and checked instructions. Each interactive session owns a stack, named storage, a dictionary and any unfinished definition or parenthesized comment. The browser hosts the interpreter as a WebAssembly module. It never needs Cargo or a compilation service at evaluation time.

## Testing a session

Submit `test: pair T{ 1 2 swap -> 2 1 }T ;` in the terminal or browser console. Incomplete assertions request another line. A standalone suite runs immediately against snapshots of the current session with an empty stack on each side. No test writes, output, UI changes or temporary definitions are published. A plain prompt expression belongs in a separate submission.

Loading editor source checks its tests. The next console suite runs only its own assertions. A failed assertion includes its span and both outcomes. The previous prompt stack remains available. See [Lessons 104–106](../learning/phase-20a.md).

Submit `law: positive ( n i32 -- i32 ) assume{ n 0> } n 0> ;` to check 256 attempts with seed 42. A law submitted at the prompt probes the current session just like a test. Use the separate **Test** action to exercise all the declarations in an editor project on fresh state. Stopping a test leaves the console session untouched. [Contracts and laws](prototype-contract.md#contracts-and-laws).

## What a submission can do

A submission contains zero or more typed definitions or declarations followed by an optional expression. Definitions can call earlier words. A name can be defined once per namespace in a session. The expression starts with the current stack and may leave any number of values. A definition still has its own declared inputs and at most one output. A plain expression is specific to interactive mode.

```text
> : square ( i32 -- i32 )
... dup * ;
ok
> 3 4 + square
[ 49 ]
> "Hi" string
[ 49, String("Hi") ]
> &mut "!" push
[ 49, String("Hi!") ]
> & swap drop
input:1:8: error at `drop`: cannot drop a borrowed String
input:1:1: note: shared borrow starts here
> & len
[ 49, String("Hi!"), 3 ]
```

The printed stack grows to the right. The inspector shows its top first. Integers, tokens, locations, static text, owned strings, buffers and images can survive a submission. Each reference must be consumed by a suitable built-in or dropped before the submission ends. The REPL rejects a bare `&` even with an owner on the stack.

| Input | Effect |
| --- | --- |
| `.s` | Print the stack |
| `words` | List user words, library words and built-ins |
| `see NAME` | Show a definition or a built-in effect and description |
| `clear` | Empty the stack and keep definitions |
| `reset` | Discard the stack, user definitions and unfinished input |
| `help` | Show the command list |

Commands are recognized as whole console submissions and ignore ASCII case. Word lookup follows the same case rule. `see` preserves a user word's original spelling. The console waits for a closing `)` when a comment spans lines. Use `reset` to cancel pending input and clear the session.

Try `1 2 3 4 2SWAP`, then `DEPTH`. The result is `[ 3, 4, 1, 2, 4 ]`. Inside a word, `depth` includes the live stack below that word’s inputs. Only the declared inputs are accessible. A rejected submission such as `sample 7 over` preserves the previous five values. See [the copy and drop rules](prototype-contract.md#source-and-stack-rules).

Avoid command names for words intended for direct use at the prompt. The editor treats its input as source code. **Run** evaluates in an empty candidate session. With definitions alone it calls `main` once if present. With an explicit expression it evaluates that expression. Success replaces the session and the console can call the new words. A diagnostic preserves the last successful stack and dictionary. Editor text and console history are separate from language state.

The [v0.4.1 number words](prototype-contract.md#phase-6b-integers-and-flags) use signed 32-bit cells. For example, enter `-17`, then `0 /mod`. The zero divisor leaves `[ -17 ]` intact, so entering `5 /mod` next produces `[ -2, -3 ]`. A shift outside 0 through 31 follows the same rollback rule.

### Continue a conditional

The terminal and browser console wait for `THEN` in an unfinished [conditional](prototype-contract.md#phase-6c-conditionals). Enter these lines separately.

```text
> 77 0 IF
... 1 0 / ELSE 7 THEN
[ 77, 7 ]
> 2 IF 1 0 / ELSE 7 THEN
division by zero
> .s
[ 77, 7 ]
```

An unmatched `THEN` or a second `ELSE` ends the submission with a diagnostic. So does a definition terminator inside an open conditional. A file or editor Run needs all closing markers at once. Type `see IF` for help without opening a block.

### Continue a loop

Try **Examples → Loops and sums** in the playground. After **Run**, enter `3 sum-to` to add 6 to the stack or `see sum-to` to read [the countdown](../../examples/loops.kf).

A console waits for the matching `UNTIL` or `REPEAT` across input lines. `reset` cancels an open loop and clears the session. The editor expects a complete program. See the [loop forms](prototype-contract.md#phase-6d-loops).

```text
> 77 3 BEGIN
... dup 0> WHILE
... 1- REPEAT
[ 77, 0 ]
> BEGIN 0 UNTIL
instruction budget exceeded
> 1+
[ 77, 1 ]
```

A word and a prompt expression each have a private return stack. `9 >R R@ R> +` is a complete submission. A line ending with `9 >R` alone fails immediately because no open block remains and the return stack must balance. The console displays committed data values only.

The interpreter charges one instruction for entry, one per test and one per taken jump back, plus the instructions in the test and body. Iteration reuses the same call frame. A budget failure discards the tentative stack, definitions and resource edits. Compiled Rust loops have no submission budget. Use a finite condition or an external execution limit when running compiled programs.

### Program output

Try `65 emit 3 spaces 66 emit cr` for a line with three spaces between A and B. The [standard library](prototype-contract.md#phase-6e-standard-library) is always available, including after `reset`. Use `see space` or `see spaces` for the actual knotforth definition. Dictionary entries from the library have `library: true` and `user: false` in browser replies.

| Word | Stack effect | Text |
| --- | --- | --- |
| `EMIT` | `i32 --` | One Unicode scalar encoded as UTF-8, including U+0000. Negative numbers, surrogates and values above U+10FFFF fail. |
| `CR` | `--` | One LF byte (10) on every host. |
| `.` | `i32 --` | Signed decimal with one trailing ASCII space, including after the last number. |

`99 65 emit -7 . cr` leaves `[ 99 ]` and produces the bytes `41 2d 37 20 0a` in hexadecimal. In a terminal, an expression that prints text writes exactly those bytes in place of its automatic stack echo. Enter `.s` to inspect the stack. Other responses and diagnostics retain their existing behavior. A terminal interprets control characters, so run only trusted source there.

Each complete submission gets 8,192 output bytes shared by all calls. The interpreter buffers text until the session passes its final resource checks. On any error, including a scalar that would exceed the byte limit, the entire tentative output is discarded. Pending input, inspection and dictionary checks produce no program output. A successful retry publishes only its own text.

The Rust host calls `Session::take_output()` once after submitting and before the next input. In the browser the `output` string is separate from the `text` response and typed stack. The console inserts output as plain text and preserves its whitespace. For example, `60 emit 98 emit 62 emit` displays `<b>` literally.

### Cells and buffers

Try **Examples → Cells and buffers**. The [storage contract](storage.md) specifies the limits shared with compiled programs. A buffer holds at most 1 MiB. The session retains up to 2 MiB of buffer payloads across slots and stack owners. Each submission has 4 MiB of buffer work. `clear` releases stack owners and preserves declarations, including vacant cells. `reset` discards both. Editor Run replaces the session only after success.

The Storage panel lists declarations in source order, then buffer owners in stack order, numbered from 1 at the bottom. A location on the stack adds no second byte charge. An occupied zero-length slot shows 0 bytes. A vacant slot has no length. The preview starts at index 0 and shows at most 16 bytes. An ellipsis means there are more bytes.

### Inspect generated words

Open **Examples → Defining words**. A successful Run leaves `[ 43, 3 ]`. `words` labels templates and generated entries. `see adder` shows the template. `see add-42` shows its checked effect, captured value, template location and original declaration. Locations are one-based line and character positions in the retained definition source, which omits past prompt expressions. A later staged call that fails inside a retained helper names the `dictionary` location and the current `input` site separately.

`1 ' add-2` leaves an integer and a token for `add-2 ( i32 -- i32 )`. `execute` produces 3. An incompatible target or attempted redefinition leaves the prior stack and dictionary intact. `clear` releases tokens but preserves definitions and compile-time work already charged. `reset` removes all three. Successful editor Run creates a fresh dictionary. An open bracket can continue on the next line.

The web adapter marks each dictionary entry as `builtin`, `library`, `word`, `template`, `generated`, `compiler`, `constant`, `record`, `field` or `generic` in its `kind` field. The inspector renders origin text with ordinary text nodes. No function addresses are exposed. See the [staging rules](prototype-contract.md#phase-8-compile-time-expressions).

### Inspect compiled instructions and captures

Choose **Examples → Compile-time code** and press **Run**. Use `see base` for the computed value 20, `see double!` for the compiler recipe and `see lift` for the capture values and code location. The result of `1 lift` is 42. Try `4 lift` to get 48. Private helpers have no dictionary rows.

Leave a token with `1 ' lift`. Submit `[ 3 { drop } ] make boost bad`. The diagnostic names the closing brace and the attempted definition. `execute` still calls the earlier lift. Use `see compiler:`, `see code(` and `see captures(` for syntax help.

### Read a checksum

Choose **Examples → Checksums** and run it. The stack contains −873187034, the original string and 9, bottom to top. Type `see crc32` for the effect. Each call uses one shared loan and counts the UTF-8 bytes read against the text budget. For a rollback check, type `drop` then `&mut swap & crc32`. After the conflicting borrow, `& crc32 nip` still reads the original string. See the [binding review](rust-bindings.md).

### Inspect records and generic calls

Run **Examples → Records and generics**. The result is 42. Enter `see keep` to find its declared effect and the checked `i32 -- i32` and `Label -- Label` instances. `see Label.text` describes a field move. The stack shows records by type and field values in declaration order.

Enter `"hi" string Label keep`, then try `dup`. The attempted copy fails and the label remains on the stack. `Label.text & len nip` consumes it and leaves the byte count 2 above 42. The [record rules](prototype-contract.md#phase-11-records-and-generic-words) apply to both REPLs.

`clear` removes stack values and keeps definitions. `reset` discards record names, generic definitions and their inspection history. Each check builds its private instances from the current source. Inspecting a previous success does not bypass the next type check. Text, buffer and image retention limits include values inside records.

## Project libraries

Choose **Examples → Modules and libraries** to get a caller and three local library sources. Open **Libraries** to inspect or download an attachment. Choose **Edit in editor** to change it. Use **← Root** to return without discarding unsaved source. **Replace files** selects the entire library set. **Remove all** clears the attachments. Opening a different local caller keeps the attachments for reuse. Choosing another built-in example replaces the project. The source download button saves the visible file. Download edited files before replacing them.

Each file contains one [module](prototype-contract.md#phase-12-modules-and-libraries). Press **Run** to check the whole project. The combined source budget for interactive use is 64 KiB, including a newline after every library. The existing retained dictionary limit also applies. Reset clears the running session. It leaves the editor and its attachments ready to run again.

The [terminal](../development.md#try-modules-and-libraries) accepts repeated `--lib FILE` and `--stdlib NAME` options. Start `kforth repl --stdlib numeric` or choose **Libraries → Add Numeric** in the editor. Import [Numeric](standard-library.md) with `use: Numeric`. In the browser, press **Run** to load the project before using its words in the console. Use `use: Double` in the console after supplying the file and its dependencies. Definitions between `module:` and `;module` can span input lines. A completed `use:` persists across later submissions. `words` shows imported public members by qualified name. `see` accepts an unambiguous short spelling or an accessible qualified name. Private names remain hidden.

The Rust API `Session::run_with_libraries(source, &[lib_a, lib_b])` and JavaScript `engine.run(source, [libA, libB])` accept source strings. Omitting the JavaScript list preserves single-file behavior. An invalid header, dependency failure, checker error or runtime failure leaves the previous dictionary, tokens, stack and storage available. A successful run starts a fresh session. An edit to library attachments affects the next Run.

### Locked browser projects

In **Libraries**, select **Combined** or **Difference** for the built-in samples. The [build script](../../web/build.py) embeds two canonical CLI bundles and the checked-in example lock. Both the hosted page and standalone HTML use the same controls. All reads are local.

To load another project, choose a [bundle](packages.md#portable-offline-bundles) and an independently trusted lock. Press **Verify and open**, inspect the package names, versions and modules, then choose **Done** to review the caller. The lock protects dependencies. Verify the caller separately before execution. A lock downloaded from the same untrusted sender cannot authenticate the bundle.

| Action | Editor and build | Console |
| --- | --- | --- |
| Verify and open | Stage both files. On success replace the entire project and discard the old build. A stale read or a failure leaves both intact. | Keep the current session and saved tokens. |
| Run | Use the edited caller and verified sources. | Replace the session on success, including the direct import rules. A definition-only caller with `main` runs it once. |
| Compile | Check project visibility and send the exact editor texts to the isolated compiler worker. Offer the latest successful Wasm download. | Keep the current session. |
| Edit a library | Invalidate the artifact. Block Run, Compile and Save bundle while any locked source differs. **Restore libraries** keeps the caller and restores all locked dependencies. | Keep the current session. |
| Save bundle | Check the caller as a program and export it with the same canonical lock and dependency bytes. **Save lock** copies the trusted input separately. | Keep the current session. |

**Remove libraries and lock** returns to the ordinary attachment workflow. To accept new dependency bytes, review them in the local project, update its lock explicitly and export a fresh bundle. See [Lesson 97](../learning/phase-19.md#97--what-survives-a-failed-open).

The [engine](../../web/engine.js) passes raw byte arrays to the [Rust adapter](../../src/web/bundle.rs) before any textarea sees the source. Limits are 8 MiB for a bundle, 4 MiB for the lock and 64 KiB for combined editor source including one separator per library. The adapter also checks the initial caller without executing it. The loaded graph stays separate from the dictionary. Run uses the graph in Wasm. Compile compares the attachments to the original verified strings and checks the caller's imports against that graph before starting a worker. The [offline tests](../../tests/browser_bundles.py) compare both the returned bundle and the generated Wasm with the CLI.

### Locked terminal projects

Run `kforth repl --project examples/library` or pass `--bundle FILE --lock TRUSTED`. The [project loader](packages.md#locked-projects-in-the-cli) checks the selected caller and dependencies. The terminal starts with the caller’s definitions and imports, an empty stack and no implicit call to `main`. Enter `main` or `4 combined` for 20. A later `use: Base` fails because the caller has no direct dependency on Base. The rule applies inside new inline modules too.

Between submissions, `.reload` opens the same selection into a fresh session. A successful reload discards prompt edits, stack and storage. A failed reload writes a diagnostic to stderr and leaves them available. `clear` only empties the stack. `reset` returns to a blank session. Use `.reload` to restore the project. The editor’s Run action retains its existing behavior.

## Tasks in an interactive session

A quoted word may survive between prompts. A [task handle or channel endpoint](prototype-contract.md#phase-12a-tasks-and-channels) must be consumed before the submitting frame ends. Enter `: sq ( i32 -- i32 ) dup * ; 10 ' sq spawn 20 ' sq spawn join swap join +` in one submission. The answer is 500. The worker sees only its input, with an empty return stack. A failed job, exhausted budget, closed peer or deadlock discards tentative output, changes and definitions.

## Execution and rollback

1. The [session](../../src/repl/mod.rs) retains definition source and appends the new input for checking. Existing definitions are rechecked. Earlier expressions never run again. Diagnostics resolve each span against either the retained dictionary or the submitted text.
2. The [checker](../../src/checker/mod.rs) supplies the expression with the current stack types and requires all loans to end. Word bodies follow the same rules as compiled programs.
3. The [interpreter](../../src/runtime/mod.rs) uses value IDs as slots in a call frame. A reference names its owner's slot. A shuffle only changes which IDs subsequent instructions use. An explicit clone copies the string, byte buffer or entire image. A tentative write uses copy-on-write storage to preserve the prior snapshot.
4. Only a successful evaluation within the limits commits the new stack, storage, output and definitions. The terminal, editor and console share these rules.

Prototype limits per session include 64 KiB of stored definition source with separators, 1,024 retained stack values, 1 MiB of retained text and 8 MiB of retained image pixels. Each submission accepts up to 64 KiB of UTF-8 input and has a budget of 100,000 instructions, 64 nested calls, 4 MiB of text work and 16 MiB of image work. Each conditional charges one step for the flag test, the selected instructions and one step for the exit. Nested blocks share the call frame and work budget. See [image limits](image-resources.md#limits) for the work charges. Even straight-line calls can expand exponentially. These limits bound normal interactive work and are independent of compiled program behavior.

## Interpreter debugging

Use `Session::debug` for one complete knotforth submission against the existing stack and dictionary. Use `Session::debug_run` for a new source file, including its implicit `main` when present. A successful file run replaces the old session. These entry points accept knotforth code. REPL commands, editor protocols and debugging compiled binaries are outside this interface.

```rust
use kforth::{debug::{Action, Snapshot}, repl::Session};

let mut session = Session::default();
let result = session.debug("9 4 >r 2 + r> *", &mut |s: &Snapshot| {
    let f = s.active();
    if f.at.token == "r>" {
        assert_eq!(f.data.items[0].display, "11");
        assert_eq!(f.returns.items[0].display, "4");
    }
    Action::Into
}).unwrap();
assert_eq!(result, "[ 44 ]");
```

The callback is synchronous. It can wait for a command while the actual interpreter frame remains live. The first executable operation stops before it runs. A check error produces no stop. A trap, failed retention check or `Action::Abort` discards the candidate. Only success publishes the stack, dictionary, storage, output and UI changes. A client can keep a detached display snapshot. No operation replays earlier instructions.

| Return from the callback | Next stop |
| --- | --- |
| `Action::Into` | Next source operation, including in a callee |
| `Action::Over` | Next operation in the same frame or a caller |
| `Action::Out` | Next operation in a caller |
| `Action::Continue` | Next requested pause |
| `Action::Abort` | End with `debug session aborted` |

If no such operation remains, execution finishes. For external pause requests implement [`Debugger`](../../src/runtime/debug.rs). Its `pause_requested` hook can interrupt a running step at a source boundary. Workers stay private. A pending job is displayed as a typed task and only the program’s `join` receives its result. Stepping uses the original work and depth limits, including shared worker charges. Time spent waiting in the callback does not spend instruction ticks.

**Reading a stop.** Frames run from the outermost caller to `active()`. Once the arguments enter a callee, its caller displays the unpassed prefix and its private return stack. Each entry has a frame-local slot ID, checked type and display text. A loan points to its owner’s ID. Slot numbers can change at control joins or be reused on another loop iteration. They are meaningful only within that frame at that stop.

The [display](../../src/runtime/debug/view.rs) retains the top 32 entries of each stack in bottom-to-top order and the first 32 declarations in source order. Totals reveal omitted entries. Text and source spellings show up to 80 Unicode scalars plus an ellipsis. Buffer previews show up to 16 bytes. Images, records and collections show summaries. Pending output uses the ordinary 8 KiB cap. Storage is the running candidate, including temporarily empty buffer cells. `Session::storage()` remains the committed view outside execution.

**Source positions.** Locations use half-open UTF-8 byte spans in the submission, retained dictionary or bundled `standard.kf`. In a fresh file run, the implicit call itself is hidden and its body maps to the input file. Generated frames include the invocation, template and argument. Consecutive instructions sharing an inlined source span stop together. Another loop iteration can stop at the same span again. The [terminal example](../../examples/debug.rs) and [tests](../../tests/debug.rs) exercise these rules.

## Browser boundary

[The adapter](../../src/web/mod.rs) builds as a separate Rust cdylib. [The JavaScript interface](../../web/engine.js) exposes `connect()`, then [`compile(source, libraries = [])`](#browser-compiler), `submit(line)`, `run(source, libraries = [])`, `inspect()`, `pushImage(width, height, rgba)` and `preview()`. Each connection instantiates its own module. UTF-8 input is copied into Wasm memory and the JSON reply is copied out before another request. The reply includes program output, the message, error and continuation flags, typed stack, storage, word metadata and version. Each `storage` row has `name`, `type`, nullable `value` and `length`, and a copied `preview` byte array. Changing that array has no effect on the session. The compiled program's integer export ABI is unchanged.

The playground uses `await engine.enter(line)` and `await engine.play(source, libraries)`. They return an immediate reply when possible and a promise during [worker waits](safe-concurrency.md#browser-resumption). A cancelled request resolves to `null`. The UI keeps reset and dictionary search available during the wait. A reset or a new execution invalidates earlier work. `submit` and `run` remain synchronous for existing callers. All paths use the same checker.

For [browser controls](browser-controls.md), `connect(available)` accepts a function returning three flags in button, label, canvas order. All are off by default. The host calls `await engine.event("click")` or `await engine.event(JSON.stringify([x,y]))`. The `ui` reply contains nullable button and label strings, click and point registration flags, grid dimensions and a nullable marker pair. Publish the view only on success. A failed event preserves the caller stack, previous bindings, storage and visible view.

The image adapter accepts a `Uint8Array` or `Uint8ClampedArray` with exactly four bytes per pixel. A valid import pushes one owner without resetting definitions. Unfinished input blocks import. The JSON stack contains only a summary such as `Image(256×256, RGBA8)`. The separate `preview()` call returns `null` or a snapshot of the highest image as `{width, height, rgba}` with a copied `Uint8ClampedArray`. Editing those bytes cannot mutate the session.

[Browser tests](../../tests/browser.py) compare the native and browser REPLs with [the compiled host cases](../../tests/hosts.py), compare diagnostics, and test the editor, dictionary, stack, history and standalone HTML. A browser reload starts a new session. Files move through the local open and download controls.

## Browser compiler

**Compile** or **Ctrl/⌘ + Shift + Enter** takes the unsaved root and every attachment, even while a library is visible. The [result panel](../../web/compiler.js) reports progress and the revision that produced the outcome. A successful compile shows byte size and export names. **Run** continues to interpret the whole project. Compiling cannot change a pending console submission.

One revision covers all files. An edit, root load, library replacement or removal, or example change advances it and discards the artifact and diagnostic. Merely switching the visible file preserves the result. Repeated attempts at one revision have distinct request numbers. A new attempt, a session reset or hiding the page via `pagehide` retires earlier attempts. Both late results and late errors are ignored. Reset preserves the source.

Location buttons select the exact range in the original file, including a loan or expansion site when present. [The editor](../../web/editor.js) uses attachment numbers even when different files share a name. It normalizes CRLF and CR to LF at import and converts byte offsets to UTF-16 indices at selection time.

`engine.compile(source, libraries = [])` is synchronous. Pass a root string and an array of complete library strings. The [compiler adapter](../../src/web/compiler.rs) resolves these files, checks ownership and emits a validated `wasm-direct` module. It neither calls the program's entry points nor reads or changes the interactive session. A program needs an eligible export. It can omit `main`. See [Lesson 83](../learning/phase-17.md) for a runnable call.

| Result | Fields |
| --- | --- |
| `error: false` | `bytes` is a copied `Uint8Array`. `sources` starts with `"editor"` followed by module names in attachment order. Each entry in `exports` has a `name`, an `inputs` array of type names and an `output` type or `null`. Only user exports appear. |
| `error: true` | `diagnostic` contains `stage`, `message`, `truncated` and `location`. It can also contain a `borrow` or `expansion` location. There are no bytes or signatures. |

Stages are `input`, `link`, `check`, `emit` and `limit`. A location is `null` for a failure without a source span. Otherwise `source` is 0 for the root or the original one-based attachment number. `start` and `end` form a half-open UTF-8 byte range in that file. `line` and `column` start at 1 and count lines and Unicode scalar values. JavaScript string indices count UTF-16 code units. To recover the token, slice the encoded bytes before decoding.

The adapter accepts up to 64 KiB of UTF-8 source including one separator byte per library. The encoded JSON pair `[source, libraries]` may occupy up to 393,232 bytes including escapes. It publishes at most 1 MiB of Wasm and 512 KiB of metadata. A diagnostic message is limited to 4,096 bytes on a UTF-8 boundary. These limits govern transfer sizes. They do not cap peak compiler memory or execution time.

At the Wasm boundary, `prepare_compile` invalidates any previous reply even if the request is too large. Write the encoded pair at the returned nonzero pointer. Call `compile_project` to consume it and read the metadata using its return address and `compile_reply_size`. Success makes `artifact_ptr` and `artifact_size` available. Both are zero after a failure. [JavaScript](../../web/engine.js) copies the bytes before returning so later allocations can reuse or grow Wasm memory safely.

### Isolated compilation and calls

The [playground](../../web/compiler.js) uses `await engine.isolated.compile(source, libraries = [])`. It sends an encoded snapshot and the precompiled knotforth engine module to a new Web Worker. The worker instantiates the engine and uses the same compiler adapter and reply format as `engine.compile`. The synchronous API remains available to existing clients. The page never retries a failed worker job synchronously.

`await engine.isolated.invoke(program, name, args = [])` takes a successful compiler result and a public export with matching signed i32 inputs. It transfers a **copy** of the program bytes to another new worker. Each call starts with fresh globals and memory. Success returns `{value, output}`, where `value` is an integer or `null` for void. The worker reads at most 8,192 bytes of UTF-8 from the post-call memory buffer. A trap publishes neither text nor a return value.

The [worker protocol](../../web/engine.js) allows one isolated job per connection, independent of the REPL's task scheduler. Starting another job supersedes the previous one. Each request carries an ID and a kind, `compile` or `invoke`. Success and failure replies carry the ID. The page ignores obsolete replies. The compiler transfer limits above apply. Input rejected before dispatch, invalid calls, worker failures and traps reject the promise. Located compiler diagnostics remain ordinary compile replies.

The page allows 10 seconds for compilation and 5 seconds for a call, including worker startup. It checks the deadline again when the reply arrives. A timeout rejects with `TimeoutError`. `engine.isolated.cancel()` rejects an active job with `AbortError`. Completion, failure and cancellation clear the timer, terminate the worker and revoke its script URL. Browser scheduling can delay timer delivery. The timeouts and transfer limits do not enforce a peak memory quota.

| Action | Current module | Console |
| --- | --- | --- |
| Stop or timeout during compilation | None | Preserved |
| Stop, timeout or trap during a call | Available for another fresh call | Preserved |
| Edit the project or use **Reset build** | Discarded | Preserved |
| **Reset session** or the `reset` command | Discarded | Cleared by the session reset |

A `pagehide` event also retires the project job and artifact. If browser policy blocks blob workers, compilation and compiled calls report an error. The interpreter's **Run** and console actions keep their existing behavior.

### Arguments and downloads

The [caller](../../web/compiler.js) offers a button per word for up to three exports if all take zero arguments. Otherwise the selector shows each public stack effect. Enter one argument per input, left to right, with the top of the stack last. **Call** or Enter in an input submits the form. After trimming outer whitespace, accept only an optional ASCII sign and one or more decimal digits in the range −2147483648 through 2147483647. Incomplete, fractional, exponential, hexadecimal and out-of-range fields fail before dispatch. The worker API checks the arity and numeric values independently.

Changing the selection or an argument clears the previous result. A successful call displays the integer (including 0) or `void`. A separate **Output** area preserves nonempty text, including spaces and newlines. A trap shows only an error. A call never alters the saved module.

**Download Wasm** uses the retained bytes of the latest successful build and the root filename with a `.wasm` extension. The file bar still saves the visible source. A new download replaces the temporary object URL. A timer revokes its own URL after one second. Editing the project, recompiling, resetting or leaving the page retires any remaining URL and the old controls. A previously saved file remains usable. See [Lesson 86](../learning/phase-17.md#86--which-program-did-you-download) for a minimal host.
