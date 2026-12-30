# Phase 20 · Editor tools

## 98 · Which edit does this error belong to?

Open [the loan fixture](../../tests/fixtures/loan-error.kf). In an unsaved copy, replace `é` with `🦀` and use Windows line endings (CRLF). Predict which `&` the checker will underline and where it will stop.

```forth
: conflict ( -- )
    "🦀" string &
    swap & drop
    drop ;
```

Run the [workspace example](../../examples/workspace.rs) from a source checkout. It keeps both versions in memory and leaves the file on disk alone.

```sh
cargo run --locked --example workspace
```

### Which loan survives?

<details>
<summary>Trace the checker’s stack from left to right</summary>

Let S be the owner and A and B be two shared references to it. The rightmost value is on top.

| After | Stack | Live loans |
| --- | --- | --- |
| `"🦀" string &` | S A | A |
| `swap` | A S | A |
| second `&` | A S B | A and B |
| first `drop` | A S | A |
| final `drop` | A S | A prevents dropping S |

The second shared borrow is legal. The [loan checker](../../src/checker/loans.rs) points back to the **first** `&`. Replace the second one with `&mut` and the error moves up to that request for exclusive access.

The checker follows abstract values and their identities. A traditional Forth stack trace might show an address in a running program. Here there is no running frame. The checker rejects the definition before a string is allocated by user code.

</details>

### Where should the underline go?

The terminal says the first loan starts at line 2, column 16 in both files. Try subtracting one from both numbers. Which character does the result select in the edited buffer?

<details>
<summary>Compare the bytes and the characters</summary>

In the saved file `&` starts at byte 34, UTF-16 position `(1, 15)`. In the edited one the first line break takes an extra byte and the emoji takes four bytes where `é` took two. The loan now occupies `37..38`. The final `drop` occupies `61..65`.

The CLI counts Unicode scalar values from one. In the edited line the prefix before `&` occupies 18 UTF-8 bytes, 16 UTF-16 units or 15 scalars. Zero-based UTF-16 character 15 selects the preceding space. Select `(1, 16)..(1, 17)` for `&` and `(3, 4)..(3, 8)` for `drop`. Both end positions are exclusive.

The [mapper](../../src/tooling/position.rs) counts a CRLF pair as one line break and rejects its midpoint. To verify a range, convert both ends back to bytes in the same file revision and read that slice.

</details>

### Which result can the editor show?

Replace the last `drop ;` with `swap drop drop ;`. Predict the new stack, then imagine the checker for the broken buffer finishes **after** the repaired one. Finally close the buffer without saving.

<details>
<summary>Follow the two reports and the close</summary>

The repair changes `A S` to `S A`, consumes A, then releases S. The result matches `( -- )`. A current report with zero diagnostics clears the old underlines. A stale report is discarded entirely. Treating both cases as an empty list could erase an error introduced by a newer edit.

Close restores the saved `é` text, including its original problem. The loan starts at byte 34 again. Compare the [two callers](../../tests/tooling.rs) by running `cargo test --locked --test tooling only_current_dependency`. Now the callers stay unchanged and an edit in a shared library makes both fail.

</details>

Try T56, D56, R56 and W56 in the [practice file](practice.jsonl) before reading the [worked answers](checks.md#phase-20--editor-tools). The [workspace contract](../tech-direction/prototype-contract.md#editor-workspace-revisions) covers locked inputs and generated words.

## 99 · What clears an editor error?

An editor shows the bad `drop` from Lesson 98. You type a repair. What should the server send when the change passes checking? What would happen if it sent nothing?

From a source checkout, run the [Python client](../../examples/lsp.py) against a native build. The client uses the [recorded messages](../../tests/fixtures/lsp-loan.jsonl). It never writes the edited file.

```sh
cargo build --locked
python3 examples/lsp.py target/debug/kforth
```

### Follow one repair

Version 1 contains the same two shared borrows as before. In version 2 the editor replaces the last `drop` with `swap drop drop`. Trace the values immediately before and after the replacement.

<details>
<summary>Compare the value stack with the message sequence</summary>

Before the original `drop` the stack is `[ A S ]`, with loan A below owner S. The replacement makes `[ S A ]`, then `[ S ]`, then `[ ]`. The checker can now prove that releasing S is legal.

| Client sends | Server returns |
| --- | --- |
| `initialize` | A response selecting UTF-16 |
| `initialized` | No reply |
| `didOpen`, version 1 | A diagnostic for `drop` and a link to the first `&` |
| `didChange`, version 2 | An empty diagnostic list for version 2 |
| `didClose` | A final empty list for this URI |
| `shutdown`, then `exit` | A null result for shutdown, then process exit |

The editor retains the latest published list for a file. Silence after a successful repair would leave the previous underline visible. In contrast, a cancelled check must stay silent about its obsolete findings. An empty list from that check might erase a newer problem.

</details>

### Count the right units

The recorded open message contains one 🦀. Predict the difference between its byte length and its character count. Compare them from a Python prompt in the repository root.

```python
from pathlib import Path
body = Path("tests/fixtures/lsp-loan.jsonl").read_bytes().splitlines()[2]
print(len(body), len(body.decode()))
```

<details>
<summary>Find three different uses of length</summary>

The body has 224 UTF-8 bytes and 221 Unicode scalars. The emoji occupies four bytes, one scalar and two UTF-16 units. The [frame reader](../../src/tooling/wire.rs) uses the byte count. The editor uses the negotiated units to select the first `&` at `(1, 16)`. The workspace converts that position back to byte 37 in the source text inside the message.

Using 221 in the header cuts off the last three bytes of the JSON body. Those bytes now appear before the next header. A debug print on the server’s stdout can damage the connection in the same way. The Python client prints a trace on its own terminal after reading complete frames.

</details>

### Check without running

Would this complete file receive a diagnostic? Would opening it print an A?

```forth
: main ( -- i32 ) 65 emit 1 0 / ;
```

<details>
<summary>Separate checking from execution</summary>

The declared result is one integer. The checker follows the stack effects of `emit` and `/`. It does not call `main`. The program opens cleanly and the server emits only protocol frames. Entering `65 emit 1 0 /` directly in the REPL does execute the expression and reports division by zero.

Now try `[ 1 0 / ] constant answer` in a source file. The bracketed expression must yield a value during checking. The checker reports the division and links the generated name `answer`. This explains why a compile-time error can have two source locations even when no program has started.

</details>

Run `cargo test --locked --test lsp` to replay the protocol checks. Try T57, D57, R57 and W57 in the [practice file](practice.jsonl) before reading the [answers](checks.md#live-diagnostics). The [server guide](../tech-direction/language-server.md) includes a two-caller example.

## 100 · Which word did I call?

Predict the result of `4 dup Double::scale swap Triple::scale +`. Both modules export a word called `scale`. If the two hovers show the same stack effect, can you safely swap one call for the other?

Run the [navigation client](../../examples/navigation.py) from a checkout. It starts a local server and asks about real examples. The final command starts a separate terminal where you can run `main`, then `exit`.

```sh
cargo build --locked
python3 -B examples/navigation.py target/debug/kforth
cargo run --locked -- repl --project examples/library
```

<details><summary>Trace the two calls</summary>

The rightmost entry is on top. Both definitions accept one integer and return one integer.

| After | Data stack | What changed |
| --- | --- | --- |
| `4 dup` | `[ 4, 4 ]` | Keep an input for each call. |
| `Double::scale` | `[ 4, 8 ]` | The private factor in `double.kf` is 2. |
| `swap` | `[ 8, 4 ]` | Bring the original input to the top. |
| `Triple::scale` | `[ 8, 12 ]` | The factor in `triple.kf` is 3. |
| `+` | `[ 20 ]` | Add the results. |

The [caller](../../examples/library/combined.kf) reaches two different files at exactly the same line and column. Replacing the second call with the first still checks and yields 16. In the project terminal, compare `4 Double::scale`, `4 Triple::scale` and `4 scale` on separate lines. The last is ambiguous. Try `Double::factor` too. Even a qualified name must be public to cross that boundary.

</details>

Now reverse the puzzle. In [generics.kf](../../examples/generics.kf) both calls reach one declaration. What should each hover say?

```forth
record: Label ( text String ) ;
generic: keep ( T -- T ) ;
: measure ( i32 -- i32 )
    keep
    "café" string Label keep
    Label.text & len nip + ;
```

<details><summary>Follow the owner through the second call</summary>

Try these definitions in a fresh REPL, entering each definition on one line. Run `37 measure`. The first `keep` passes through a copyable `i32`. The second moves a `Label` and returns ownership of that same label. Its text prevents copying. The stack now holds `[ 37, Label ]`.

`Label.text` consumes the label. The string remains on the stack when `&` lends it to `len`. That built-in consumes the shared borrow, leaving `[ 37, String, 5 ]`. The final `é` occupies two UTF-8 bytes. `nip` discards the owner and `+` gives 42. Removing `&` makes `len` fail during checking, before execution.

The [checker index](../../src/checker/navigation.rs) looks up the spelling at the original source position. After a successful check it can also inspect the operands at that call. The declaration still says `T -- T`, even though the two calls have different concrete effects. The editor never runs `measure` to discover a type.

</details>

The sample client finishes with an unsaved file. The cursor is just after `sc`. Predict the replacement, then try to finish the word so that the checker accepts it.

```forth
use: Double
: app ( -- ) "🦀" drop Double::sc
```

<details><summary>Apply the edit and repair the stack</summary>

On zero-based line 1, replace UTF-16 characters 23 through 32 with `Double::scale`. The exclusive end is 33. Replacing just `sc` would repeat the module qualifier. The crab occupies two UTF-16 units and four UTF-8 bytes.

Adding `;` now exposes a stack underflow. Completion tells us which names are visible. We still owe the call an input and must consume its result. In the library project terminal try `: app ( -- ) "🦀" drop 4 Double::scale drop ;` and then `app`. It leaves the stack unchanged.

While the final terminator is missing, the [workspace](../../src/tooling/mod.rs) can recover declarations for navigation. It keeps the real error and never checks the temporary repair as program text. An incomplete generic call may therefore show only a declared signature. See the [navigation tests](../../tests/navigation.rs) for the case where two callers even disagree about which file a definition belongs to.

</details>

## 101 · Where did the 4 go?

Predict both stacks just **before** `r>`. When you see `>r` in the trace, has the 4 moved yet?

```forth
9 4 >r 2 + r> *
```

From a source checkout, run the [debug example](../../examples/debug.rs). The first command prints every stop. The second lets you choose each step.

```sh
cargo run --locked --example debug
cargo run --locked --example debug -- --step
```

<details><summary>Follow the 4 through the trace</summary>

Each row shows the state before the named operation. The top of each stack is on the right.

| Before | Data stack | Return stack |
| --- | --- | --- |
| `9` | `[]` | `[]` |
| `4` | `[9]` | `[]` |
| `>r` | `[9, 4]` | `[]` |
| `2` | `[9]` | `[4]` |
| `+` | `[9, 2]` | `[4]` |
| `r>` | `[11]` | `[4]` |
| `*` | `[11, 4]` | `[]` |

The product is 44. The first column of the terminal trace counts down from 100,000. Each of these seven operations costs one instruction, including `>r` and `r>`.

Here is the implementation surprise. The [checker](../../src/checker/mod.rs) assigned slot 0 to 9 and slot 1 to 4. `>r` can leave the physical 4 exactly where it was. The [debugger](../../src/runtime/debug.rs) puts slot 1 on its saved list. The addition creates a new slot for 11. Reading every occupied slot would show old operands and lose the order of the two stacks.

</details>

Now try a call. Run the next command, press Enter once and stop before `share`. Predict what `into` and `over` will each show. Try them on separate runs.

```sh
cargo run --locked --example debug -- --step --file examples/guard.kf
```

<details><summary>Compare entering and crossing a call</summary>

`into` stops before `dup` inside `share` with 0 as the argument. The caller has passed its only value, so its visible prefix is empty. Each word has a private return stack. In knotforth the debugger displays the chain of callers separately from the values saved with `>r`.

`out` now stops in `main` before 4, with the first result 0. Choosing `over` at the first call gets you to the same place. Both paths execute the selected arm. `continue` finishes the run. The three calls return 0, 25 and −20, giving 5.

The first stop in `main` has 99,999 instructions left. The implicit call to `main` spent one charge. It has no token in the file, so the first displayed location is the first operation in its body.

</details>

Finally, try a loan and a write. Predict when the loan ends and when a pending write becomes visible to the next submission.

```sh
cargo run --locked --example debug -- '"café" string & len nip'
cargo run --locked --example debug -- --step '3 variable score 9 score ! 65 emit score @'
```

<details><summary>Inspect an owner and abandon a tentative change</summary>

Before `len` you should see `String #1 "café"` and `&String → slot 1`. Only the owner and a description of its loan are displayed. `len` consumes the loan and leaves the owner beside 5. `nip` drops the owner. Keeping a copy of a display entry cannot prolong the loan.

For the write, enter `into`, `over`, then press Enter three times. At the second `score` the candidate cell contains 9 and pending output contains A. Enter `abort`. The example reports the abort and publishes no program text. The pending preview belongs to the debugger. Repeat and choose `continue` at the first stop to publish A and finish with 9.

The [rollback test](../../tests/debug.rs) starts with an existing cell and the stack `[77]`. After abort the committed cell is still 3 and 77 is still on the stack. This is a useful distinction when testing a debugger. Seeing a tentative value tells us where execution paused. Reading the session afterwards tells us whether it committed.

</details>

## 102 · Why did this reference expire?

You pause at `dup`, ask for the data stack and see 0. You continue and stop at the very same `dup`. What should the old request return this time?

Predict the three arguments and the values each call leaves behind. Here is the executable part of [guard.kf](../../examples/guard.kf).

```forth
export : share ( i32 -- i32 )
    dup 0= IF
        drop 0
    ELSE
        100 swap /
    THEN ;

: main ( -- i32 )
    0 share 4 share + -5 share + ;
```

Try a small [Python debugger client](../../examples/dap.py) from a checkout. It starts `kforth dap` locally and puts a breakpoint on line 3. It also asks for a breakpoint on line 1, a comment in the original file.

```sh
cargo build --locked
python3 -B examples/dap.py target/debug/kforth
```

<details><summary>Trace the calls before opening the debugger</summary>

Each stop is **before** `dup`. The caller has already handed over the divisor. The stack shown for `main` contains only the values that stayed behind.

| Visit | In main | In share | Returned |
| --- | --- | --- | --- |
| 1 | `[]` | `[0]` | 0 |
| 2 | `[0]` | `[4]` | 25 |
| 3 | `[25]` | `[-5]` | −20 |

The first call takes the zero branch. Stepping out returns to `main` with 0 before the next literal, 4. The first `+` combines 0 and 25. The last combines 25 and −20 to give 5. Both return stacks remain empty. A caller frame and a value saved by `>r` have different jobs.

</details>

<details><summary>Follow one request from the editor to the interpreter</summary>

The checker can identify an instruction at `dup` and prove both arms return an integer. It cannot tell the editor which invocation a person will pause in. A breakpoint describes a place in the loaded source. A stop describes one visit to that place.

The [adapter](../../src/tooling/dap/mod.rs) sends a `stopped` event. The client asks for `stackTrace`, chooses the top frame, asks for `scopes`, then uses the data stack’s `variablesReference` with `variables`. A client can keep the displayed text for comparison. On resume the [reference](../../src/tooling/dap/inspect.rs) expires. A fresh request using it must fail. Ask for new frames and scopes to read 4.

Try deleting `stepOut` and its matching reads in a copy of the example. The second stop now lands directly on `dup`. Even with the same line, frame depth and stack shape, the earlier reference still expires. Reusing a frame number alone can quietly substitute 4 for the first observation of 0.

</details>

<details><summary>Try to fool the debugger with a one-character edit</summary>

In a temporary copy change `4 share` to `5 share` before launch. The calls now return 0, 20 and −20, for a total of 0. If you make that edit **while paused**, continuing fails. The file still has the same length and line breaks. The [source map](../../src/tooling/dap/source.rs) compares the saved bytes of the caller and all attachments to the launch revision. Start a new session to run the edit.

A stop can show an uncommitted write. In `65 emit 100 0 /` the letter A is pending when division fails. Only the error is published. Examining a stack in a paused knotforth run never executes a new Forth word in that run.

</details>

Run `cargo test --locked --test dap` to exercise real pipes and cancellation. Try T60, D60, R60 and W60 in the [practice file](practice.jsonl) before reading the [answers](checks.md#source-breakpoints). See the [protocol guide](../tech-direction/debug-adapter.md) for the message order.

## 103 · Why did the debugger stay on line 5?

Predict what a single **Step Over** will do when execution stops at `len` in [loan.kf](../../examples/zed/loan.kf). Which value disappears? What will the next highlighted line be?

```forth
\ Try replacing "len nip" with "swap drop len", then undo.
: main ( -- i32 )
    4 >r
    "café" string &
    len nip
    r> + ;

export : loan ( -- i32 ) main ;
```

The terminal calls the private `main`. A browser host calls the public `loan` word, which runs the same body. Both should give 9.

Follow the [Zed guide](../tech-direction/zed.md). Try the invalid replacement first. Undo, save and set a breakpoint on line 5. Launch **kforth · Loan and return stack**, continue past entry, then inspect **Variables**. You can repeat the same run from the checkout without an editor.

```sh
cargo run --locked --example debug -- --file examples/zed/loan.kf
cargo test --locked --test dap zed_loan
```

<details><summary>Compare the stacks before and after the step</summary>

Here the top is on the right. Zed lists the top item first.

| Before | Data | Return |
| --- | --- | --- |
| `&` | `["café"]` | `[4]` |
| `len` | `["café", &String]` | `[4]` |
| `nip` | `["café", 5]` | `[4]` |
| `r>` | `[5]` | `[4]` |
| `+` | `[5, 4]` | `[]` |

`len` consumes the shared reference and counts five UTF-8 bytes. The owner survives. The next instruction is `nip` on **the same line** at column 9. The scope has new values even if the line highlight looks identical. `nip` discards the owner. Continuing restores 4 and adds it to 5, leaving 9.

</details>

<details><summary>Explain the red underline before running anything</summary>

The grammar can color `swap drop len`. It has no loan information. After `swap` the reference is below the string. The checker rejects `drop` because the reference still needs its owner. Replacing the sequence with `len nip` ends the loan first. Merely using `len drop` discards the length and leaves the string for an integer addition.

On the [recorded connection](../tech-direction/zed.md#recorded-session), the language server published the error for edit 13 and an empty list for edit 14. Opening the file did not launch the debugger. Saving the repair makes it available to the separate process that reads the program on launch.

</details>

<details><summary>Follow a name into a library</summary>

Open [combined.kf](../../examples/library/combined.kf) and jump from `Triple::scale` to its definition. The [extension](../../editors/zed/src/lib.rs) translates the [worktree map](../../.zed/kforth.json) into library text and file URIs. The server can find `triple.kf` before that file has an open tab. A space in the folder name becomes `%20` in an LSP URI. The debug adapter takes a filesystem path with the actual space.

A second experiment exposed a timing problem. A client can process an old resume reply after a newer stop. The adapter's log then shows a breakpoint while the editor still says running. The Zed test checks the visible values as well as the order of the frames on the wire.

</details>

Try T61, D61, R61 and W61 in the [practice file](practice.jsonl) before opening the [worked answers](checks.md#debugging-in-zed).
