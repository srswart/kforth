# Phase 17 · Compiling in the browser

## 83 · Which stack owns the answer?

Predict the result of calling `calculate(3, 4)`. If the console already holds 9, what does the console show after the call? When could a missing definition prevent this program from compiling even though it works at a Forth prompt?

```forth
export : calculate ( i32 i32 -- i32 ) + dup * ;
```

### Try it

Build and [serve the playground](../development.md#browser-playground). Open the browser's JavaScript console on the served page. This script creates a separate knotforth session for the experiment. **Run** in the playground still uses the interpreter.

```js
const {connect} = await import("./engine.js")
const vm = await connect()
vm.submit(": session-only ( -- i32 ) 7 ; 9")
const program = vm.compile("export : calculate ( i32 i32 -- i32 ) + dup * ;")
console.log(program.exports, vm.inspect().stack)
const mod = new WebAssembly.Module(program.bytes)
const calls = new WebAssembly.Instance(mod).exports
console.log(calls.calculate(3, 4), vm.inspect().stack)
const failed = vm.compile("export : hidden ( -- i32 ) session-only ;")
console.log(failed.diagnostic, "bytes" in failed, calls.calculate(3, 4))
```

<details>
<summary>Follow the two stacks</summary>

In a traditional interactive Forth session, a word added to the dictionary is available for the next definition. Here the interpreter owns `session-only` and the stack `[ 9 ]`. The [compiler](../../src/web/compiler.rs) gets a snapshot of the file and its attached libraries. It uses the same ownership checker, with no access to the live dictionary.

| Step | What the compiler knows or the new instance computes | REPL |
| --- | --- | --- |
| Compile | `i32 i32` → `i32` for `+`, then `i32 i32` for `dup`, then `i32` for `*` | `[ 9 ]` |
| Call | The host supplies `[ 3, 4 ]` | `[ 9 ]` |
| `+ dup *` | `[ 7 ]` → `[ 7, 7 ]` → `[ 49 ]` | `[ 9 ]` |
| Return | The host receives 49 | `[ 9 ]` |
| Compile `hidden` | Checking stops at `session-only`. The reply contains no bytes. The earlier instance still returns 49. | `[ 9 ]` |

The first Wasm module is the Rust compiler adapter and knotforth engine built ahead of time. The second is the direct Wasm program that it emits locally. No Rust toolchain runs in the browser. The host chooses an exported word, so a private `main` is optional. Compiling alone calls neither.

</details>

### Exercise · Move a failure across files

Try these two calls on the same `vm`. Predict which source the editor should highlight. Then remove the error and call `cost(-3)`.

```js
const root = "use: Rates export : cost ( i32 -- i32 ) twice ;"
const rates = "module: Rates pub : twice ( i32 -- i32 ) 2 * ; ;module"
console.log(vm.compile(root).diagnostic)
console.log(vm.compile(root, [rates.replace("2 *", "2 missing")]).diagnostic)
```

<details>
<summary>Repair and verify</summary>

With no attachment, `Rates` in the root is unknown (source 0, column 6). With the broken attachment the error moves to `missing` in source 1. Supplying the original library fixes it.

```js
const built = vm.compile(root, [rates])
const {cost} = new WebAssembly.Instance(new WebAssembly.Module(built.bytes)).exports
console.log(built.sources, cost(-3), cost(0), cost(4))
```

Expect `["editor", "Rates"]` and −6, 0, 8. Replacing `*` with `+` also type-checks. It gives −1, 2, 6. Try input 2 to see how one weak test could miss the difference.

</details>

[Run the browser check](../../tests/compiler_browser.py) with `python3 tests/compiler_browser.py` after installing the [test dependencies](../development.md). It compares the offline compiler with direct CLI builds and checks the stack, attached sources and ownership errors. Continue with T41, D41, R41 and W41 in the [practice set](practice.jsonl) and [answer key](checks.md).

## 84 · Which edit produced this module?

Open the [playground](../development.md#browser-playground), leave `9` on the console stack and choose **Examples → Modules and libraries**. Change `4 combined` to `5 combined` in the root. Predict the stack after **Compile** and after **Run**.

### Trace the project

1. Press **Compile** or **Ctrl/⌘ + Shift + Enter**. Look for `combined` and the revision number. Note the console stack.
2. Open **Libraries · 3**, expand `base.kf` and select **Edit in editor**. Keep the existing declarations. Immediately below `module: Base` insert the following four lines.

```forth
: conflict ( -- )
    "é" string &
    swap & drop
    drop ;
```

3. Compile again. Follow the first location, then **Loan**. Which value does each token act on? Can adding another `drop` fix it?
4. Try replacing the last line with `swap drop drop ;`. Compile while viewing Base. Then press **Run** and use **← Root** to inspect your first edit.

<details>
<summary>Check the stack and the two locations</summary>

In the [loan example](../../tests/fixtures/loan-error.kf), let `S` represent the owner and `a` and `b` represent shared references to it. On line 3 in Base, `&` creates `[ S, a ]`. Line 4 transforms that into `[ a, S ]`, `[ a, S, b ]`, then `[ a, S ]`. Dropping `S` on line 5 would leave `a` pointing to discarded storage. A second `drop` would come too late. The repair puts `a` on top and releases it first.

The compiler checks every attached file, even a word that `combined` never calls. The error selects `base.kf:5:5`. The loan starts at `base.kf:3:16`. Both the failing and repaired builds leave 9 in the console. **Run** starts a fresh session with the edited root. Double contributes 10 and Triple contributes 15, leaving `[ 25 ]`.

</details>

### Exercise · Receive two replies

A user compiles the project twice without editing. The second attempt fails first. The older attempt finishes successfully a moment later. Both concern the same revision. Should the editor show a usable module? What if the user changed only a library or pressed Reset while waiting?

<details>
<summary>Follow the result through the implementation</summary>

The [editor](../../web/editor.js) copies the current root and ordered library strings into a request. The [compiler controller](../../web/compiler.js) distinguishes **which text** by revision and **which attempt** by request number. Starting a new request discards the previous result immediately. Only the latest attempt can publish. The error remains and there is no current module. A library edit changes the project revision. Reset retires the request and keeps the text.

In [the offline test](../../tests/compile_editor.py), `check_compile_order` delays delivery of real results. This test still checks publication order now that [Lesson 85](#85--who-can-stop-a-loop) moves compilation to a worker.

</details>

### Exercise · Find the token after an emoji

Paste this into an attachment or open it as the root. Compile and choose the location.

```forth
module: Bad
: badword ( -- ) "🙂" drop missing ;
;module
```

<details>
<summary>Why the selection starts at 39</summary>

The editor normalizes line endings before compiling. In this text `missing` starts at line 2, column 27. The prefix has 38 Unicode scalar values. The emoji uses four UTF-8 bytes and two UTF-16 code units. The Rust span is `[41, 48)` in bytes. The textarea needs `[39, 46)`. Decoding the byte prefixes and measuring their JavaScript lengths selects the seven intended characters.

</details>

Run `python3 tests/compile_editor.py` with the [browser dependencies](../development.md#test-all-three-hosts). Try T42, D42, R42 and W42 in the [practice set](practice.jsonl) before reading the [answers](checks.md).

## 85 · Who can stop a loop?

Start with `9` in the console. Choose **Examples → Worker isolation** and **Compile**. Predict what happens when you call `spin`, enter `1 +` in the console and press **Stop**. What will two calls to `tick` return?

```forth
0 variable count

export : spin ( -- )
    BEGIN 0 UNTIL ;

export : tick ( -- i32 )
    count @ 1+ dup count ! 65 emit ;

export : risky ( -- i32 )
    88 emit 1 count ! 7 0 / ;
```

### Try it

1. Press **Call spin**. While it loops, enter `1 +` in the console. Press **Stop**, or wait for the five-second timeout.
2. Press **Call tick** twice. Inspect the return value and output each time.
3. Press **Call risky**, then **Call tick**. Look for an X, a prior A or a changed counter.
4. Use **Reset build**. Check the console stack and the source.

<details>
<summary>Trace the three calls</summary>

The compiler checks that each trip around `BEGIN 0 UNTIL` leaves the stack ready for the next trip. `UNTIL` consumes the flag. Zero always repeats. The stack effect is valid, but the word never finishes. A timer in the busy worker could never run its callback. The [page owns the timer](../../web/engine.js) and can terminate the worker. The console runs separately and turns `[ 9 ]` into `[ 10 ]`.

| Word | Local work | What reaches the page |
| --- | --- | --- |
| `spin` | `[ ]` → `[ 0 ]` → `[ ]` repeatedly | A stopped or timed-out status |
| `tick` | Fetch 0, add 1, duplicate, store one copy and emit 65 | Integer 1 and text A |
| `risky` | Emit 88, store 1, then divide 7 by 0 | A trap with no text or value |

A variable in an interactive Forth session normally keeps its value between calls. Each **Call** here instantiates the same compiled bytes afresh. Repeating `tick` gives 1 again. An earlier write in `risky` cannot change another instance. Resetting the build drops the module and keeps the editor and console.

</details>

### Exercise · Repair the trap

Change only the division operands in `risky` so the word returns 2 and prints X. Compile and call it, then call `tick` again. Would reversing the operands still compile?

<details>
<summary>Check the repair</summary>

Replace `7 0 /` with `7 3 /`. Integer division gives 2, and successful return publishes X. `3 7 /` also compiles and prints X but returns 0. Either way a fresh `tick` returns 1. Recompile after every edit, including edits to an attached library.

</details>

Run `python3 tests/compiler_workers.py` with the [browser dependencies](../development.md#test-all-three-hosts). The [test](../../tests/compiler_workers.py) also forces late results and disables worker creation. Try T43, D43, R43 and W43 in the [practice set](practice.jsonl) before reading the [answers](checks.md).

## 86 · Which program did you download?

Two downloads have the same filename and size. One computes `(a + b)²` and the other computes `(a − b)²`. Can one call tell them apart? Can that call also tell you whether the host reversed the arguments?

### Follow the bytes

1. Choose **Examples → Arithmetic → Compile**. Select `calculate ( i32 i32 -- i32 )`. Enter `3` and `4` from left to right and press **Call**. The program adds to get 7, then squares to get 49. Use **Download Wasm** and rename the file `math.wasm`.
2. Change `+ square` to `- square`. The call and download controls disappear. Compile again, enter the same numbers and call. Now `[ 3 4 ]` becomes `[ −1 ]` and then `[ 1 ]`. Save this module as `edited.wasm`.
3. In a terminal with Node, run both files from the download folder.

```sh
node -e 'const b = require("node:fs").readFileSync(process.argv[1]); console.log(new WebAssembly.Instance(new WebAssembly.Module(b)).exports.calculate(3, 4))' math.wasm
node -e 'const b = require("node:fs").readFileSync(process.argv[1]); console.log(new WebAssembly.Instance(new WebAssembly.Module(b)).exports.calculate(3, 4))' edited.wasm
```

Expect 49 and 1. Both modules were 120 bytes in this build. Exactly one byte changed, from `0x6a` (i32.add) to `0x6b` (i32.sub). A byte comparison with a CLI build of each project checks the entire file. The two calls check one behavior.

### Make argument order visible

In familiar Forth you can put operands on the interactive stack and type a word. Here the compiler publishes a checked stack effect. The page builds one field per input and passes the numbers to a fresh Wasm instance. The REPL stack stays where it was. The rightmost field supplies the top item.

Try this single definition in the editor or open [numbers.kf](../../examples/numbers.kf).

```forth
export : signed-pair ( i32 i32 -- i32 ) /mod - ;
```

| Fields in order | After `/mod` (remainder, quotient) | After `-` |
| --- | --- | --- |
| `-17`, `5` | `[ −2 −3 ]` | `[ 1 ]` |
| `5`, `-17` | `[ 5 0 ]` | `[ 5 ]` |

Integer division truncates toward zero. Reversing the inputs changes this answer. Addition would hide the mistake, and even subtraction followed by squaring loses the sign.

### Exercise · Can you hear a return value?

Compile **Examples → Console output**. Predict the exact text and the result of `report()`, then compare them with `gap(0)`. Would a caller that records only the printed text know whether the result was zero or void?

<details>
<summary>Check both channels</summary>

`3 gap` prints A, three spaces, B and a newline. `0 gap` prints AB and a newline. In `7 dup . cr` the dot consumes one copy, printing a trailing space after the digit. The other copy survives as the return value. The 12 output bytes spell `"A   B\nAB\n7 \n"` and the integer result is 7. Calling `gap(0)` prints `"AB\n"` and returns void. A silent word can return 0. You need the result channel to tell.

For an independent check, save the **Console output** build as `report.wasm`. Run this in Node alongside the file. Read memory after the call because Wasm can grow memory and invalidate an earlier view.

```js
const bytes = require("node:fs").readFileSync("report.wasm");
const e = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const value = e.report();
const view = new Uint8Array(e.memory.buffer, e.__kf_output_ptr(), e.__kf_output_len());
console.log(value, JSON.stringify(new TextDecoder("utf-8", {fatal: true, ignoreBOM: true}).decode(view)));
```

</details>

Run `python3 tests/compiler_exports.py` with the [browser dependencies](../development.md#test-all-three-hosts). The [test](../../tests/compiler_exports.py) also changes a library while its editor is open and checks the resulting root module in an independent host. Try T44, D44, R44 and W44 in the [practice set](practice.jsonl) before opening the [answers](checks.md).

## 87 · Can a working download be wrong?

You changed one word in a library, compiled again and saved the program. The file opens offline. Its size looks right. The exported `report` prints the expected text and returns 7. What evidence would show that the new library made it into the file?

### Try a library edit offline

Open the [playground](../development.md#browser-playground). For the hosted version, disconnect after **Wasm ready**. For the single file, try opening it while already offline. Keep the workings of the console and the editor separate.

1. Enter `: triple ( i32 -- i32 ) 3 * ; 9` at the **console**. Check that 9 remains on the stack.
2. Put the following in the **editor**, or open the lesson kit's `main.kf`. This example extends [format.kf](../../examples/format.kf).

```forth
use: Calc
export : diff ( i32 i32 -- i32 ) Calc::delta ;
export : spin ( -- ) BEGIN 0 UNTIL ;
export : gap ( i32 -- ) 65 emit spaces 66 emit cr ;
export : report ( -- i32 ) 3 gap 0 gap 7 dup . cr ;
: main ( -- i32 ) report ;
```

3. Save the following library as `calc.kf` and attach it with **Libraries → Choose files**. Alternatively, attach `before.kf` from the kit. Compile and call `diff` with `-17` and `5`.

```forth
module: Calc
  pub : delta ( i32 i32 -- i32 ) + dup . cr ;
;module
```

4. In **Libraries**, expand the attachment and select **Edit in editor**. Replace `+` with `-`. Compile again. Try `diff(-17, 0)` and `diff(-17, 5)`. Use **Download Wasm** while the library is open.
5. Call `spin`. While it runs, enter `1 +` in the console and press **Stop** in the build panel. Call `report`. Press **Reset build**, enter `triple` in the console and finally press **Run**.

<details>
<summary>Trace the calls and the console</summary>

| Action | Compiled result and text | Console stack |
| --- | --- | --- |
| Call the first `diff(-17, 5)` | −12 and `"-12 \n"` | `[ 9 ]` |
| Change the library and compile | The old controls disappear until this build succeeds | `[ 9 ]` |
| Call the new `diff(-17, 5)` | −22 and `"-22 \n"` | `[ 9 ]` |
| Submit `1 +` during `spin` and stop it | Stopped with no result | `[ 10 ]` |
| Call `report()` | 7 and `"A   B\nAB\n7 \n"` | `[ 10 ]` |
| Reset the build and submit `triple` | The compiled module is gone | `[ 30 ]` |
| Press **Run** | The interpreter starts a fresh session and runs `main` | `[ 7 ]` |

Both versions satisfy the compiler's `( i32 i32 -- i32 )` stack effect. In the new version `[ −17 5 ]` becomes `[ −22 ]`, then `[ −22 −22 ]`. The dot consumes one copy and prints it with a space. `cr` prints a newline. The remaining copy is the result.

A familiar interactive Forth can keep a dictionary across commands. Here `triple` lives in the console's dictionary. The file compiler sees the root and its attachments. A fresh compiled call cannot consume the console's 9. The downloaded module contains the whole compiled project even when the library is visible.

</details>

### Exercise · Make the test fail on purpose

Imagine an old build arrives after the edit. The test checks only `report()` and `diff(-17, 0)`. Predict the results, then replace one input so the check must reject the old build. How would you also catch a failed network request that the application silently ignores?

<details>
<summary>Check the counterexamples</summary>

`report` never calls `delta`. Adding or subtracting zero leaves −17. Changing the second argument to 5 separates −12 from −22. The [browser test](../../tests/compiler_offline.py) also compares every byte against a fresh CLI build from the intended files. It deliberately substitutes the previous successful reply to prove the comparison fails.

An offline browser can still attempt a fetch. Record requests before loading, mark the point where the hosted client goes offline and fail on unexpected attempts even if the app catches the error. The [verification report](../evaluations/phase-17.md) shows how the test distinguishes those attempts from local workers.

</details>

Run `python3 tests/browser.py --compiler-offline` with the [browser dependencies](../development.md#test-all-three-hosts). Try T45, D45, R45 and W45 in the [practice set](practice.jsonl) before opening the [answers](checks.md).
