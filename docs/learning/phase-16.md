# Phase 16 · Conditional execution in direct Wasm

[ADV-BACKEND-007](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-007.md) · [Checker rules](../tech-direction/prototype-contract.md#phase-6c-conditionals) · [Wasm subset](../tech-direction/prototype-contract.md#direct-wasm-experiment)

## 71 · Skip a trap and keep both stacks

In the first Phase 16 compiler, a checked `IF` can become a Wasm `if` directly. The checker considers both paths. The running module chooses one. Predict which of these calls will trap, and whether the last one can still return a result.

From the repository root with the updated CLI and Node installed, run this in a POSIX shell.

```sh
module=$(kforth build tests/fixtures/branch-trap.kf --target wasm-direct)
node - "$module" <<'JS'
const bytes = require("node:fs").readFileSync(process.argv[2])
const {exports: words} = new WebAssembly.Instance(new WebAssembly.Module(bytes))
for (const flag of [0, 2, 0]) {
  try { console.log(words["trap-if"](flag)) }
  catch (error) {
    if (!(error instanceof WebAssembly.RuntimeError)) throw error
    console.log("trap")
  }
}
JS
```

The [fixture](../../tests/fixtures/branch-trap.kf) uses `IF 1 0 / ELSE 42 THEN`. Could a compiler evaluate both expressions and use Wasm `select` to choose the result?

<details><summary>Trace the three calls</summary>

The results are `42`, `trap` and `42`. The first zero bypasses the division. The flag 2 is nonzero, so the second call divides by zero. The last call can run on the same instance. The failing call did not publish a result.

`select` takes two already computed values. Computing `1 0 /` would trap even for the first zero. The [emitter](../../src/backend/direct.rs) uses a structured Wasm branch to skip those instructions. Try the command again with `--target wasm` to compare the Rust-backed route.

</details>

Now enter this definition and the two calls one line at a time in a fresh `kforth repl`. Predict the data and return stacks just before `THEN` in each call.

```forth
: transfer ( i32 i32 i32 -- i32 ) rot >r IF r> swap >r THEN r> - ;
3 7 0 transfer
3 7 1 transfer
```

<details><summary>Trace a conditional with no written ELSE</summary>

Each call starts with `[ 3, 7, flag ]` in its own frame. `rot` gives `[ 7, flag, 3 ]` and `>r` saves 3. Both paths consume the flag.

| Point | Flag 0 · data | Flag 0 · return | Flag 1 · data | Flag 1 · return |
| --- | --- | --- | --- | --- |
| After the test | `[ 7 ]` | `[ 3 ]` | `[ 7 ]` | `[ 3 ]` |
| At the join | `[ 7 ]` | `[ 3 ]` | `[ 3 ]` | `[ 7 ]` |
| After `r>` | `[ 7, 3 ]` | `[ ]` | `[ 3, 7 ]` | `[ ]` |
| After `-` | `[ 4 ]` | `[ ]` | `[ -4 ]` | `[ ]` |

The REPL retains both answers, leaving `[ 4, -4 ]`. The [browser checks](../../tests/hosts.py) call the exported [same definition](../../tests/fixtures/direct-branches.kf) on both Wasm targets.

In Forth, skipping the body simply preserves the stack. In the [checker](../../src/checker/mod.rs), `Body::conditional` represents this as an empty false arm. It assigns a fresh value ID to each position whose incoming IDs differ. Here that happens twice, once per stack. The true arm writes its incoming values before `else`. The false arm writes its values before `end`. Either way, the subtraction reads the same two local numbers. An unchanged position needs no copy.

</details>

**Counterexample.** Run `kforth check tests/fixtures/bad-join.kf`. One arm leaves an extra shared loan. The checker rejects the word at `THEN` before either compiler can run, even if a particular caller would always take the other arm.

Try T29, D29, R29 and W29 in the [public prompts](practice.jsonl) before reading the [answers](checks.md#phase-16--conditional-wasm).
