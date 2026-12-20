# Phase 17 · Compiling in the browser

## 83 · Which stack owns the answer?

Predict the result of calling `calculate(3, 4)`. If the console already holds 9, what does the console show after the call? When could a missing definition prevent this program from compiling even though it works at a Forth prompt?

```forth
export : calculate ( i32 i32 -- i32 ) + dup * ;
```

### Try it

Build and [serve the playground](../development.md#browser-playground). Open the browser's JavaScript console on the served page. This script creates a separate kforth session for the experiment. **Run** in the playground still uses the interpreter.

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

The first Wasm module is the Rust compiler adapter and kforth engine built ahead of time. The second is the direct Wasm program that it emits locally. No Rust toolchain runs in the browser. The host chooses an exported word, so a private `main` is optional. Compiling alone calls neither.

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
