# Phase 16 · Compiling checked knotforth to Wasm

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

## 72 · What survives one more iteration?

[ADV-BACKEND-008](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-008.md) adds both loop forms and `depth` to direct Wasm. Start with a fresh REPL. Predict what happens for zero and two trips.

```forth
: flip-n ( i32 i32 i32 -- i32 )
    0 max >r
    BEGIN swap r> 1- dup >r 0<= UNTIL
    r> drop - ;
3 7 0 flip-n
clear
3 7 2 flip-n
```

<details><summary>Follow the data stack and the return stack</summary>

`BEGIN … UNTIL` tests after the body. Zero trips still means one swap, so the first call computes 7 − 3 and returns 4. In the second call, the counter starts at 2.

| Point in the second call | Data stack | Return stack |
| --- | --- | --- |
| First `BEGIN` | `[ 3, 7 ]` | `[ 2 ]` |
| First `UNTIL` consumes zero and repeats | `[ 7, 3 ]` | `[ 1 ]` |
| Second `UNTIL` consumes a true flag and exits | `[ 3, 7 ]` | `[ 0 ]` |
| After `r> drop -` | `[ -4 ]` | `[ ]` |

The [checker](../../src/checker/mod.rs) verifies that both stacks have the right types and heights to repeat. It records which values replace the old ones. An ordinary `swap` can just reorder value IDs. At a loop boundary the next iteration reads the original slots again, so their contents must change.

For a swap, writing the first slot too soon turns `[ 3, 7 ]` into `[ 7, 7 ]`. The [direct emitter](../../src/backend/direct.rs) reads all changing values onto the Wasm operand stack before writing the destinations in reverse order. That temporary stack is separate from both knotforth stacks.

</details>

Now compare [two compiled loops](../../tests/fixtures/direct-loops.kf) with the same arguments. In a POSIX shell with Node and the updated CLI, run these commands from the repository root.

```sh
module=$(kforth build tests/fixtures/direct-loops.kf --target wasm-direct)
node - "$module" <<'JS'
const bytes = require("node:fs").readFileSync(process.argv[2])
const {exports: words} = new WebAssembly.Instance(new WebAssembly.Module(bytes))
for (const n of [0, 1, 2]) {
  console.log(n, words["flip-n"](3, 7, n), words.cross(3, 7, n))
}
JS
```

<details><summary>Which input distinguishes WHILE from UNTIL?</summary>

| Count | `flip-n` | `cross` |
| ---: | ---: | ---: |
| 0 | 4 | −4 |
| 1 | 4 | 4 |
| 2 | −4 | −4 |

`cross` moves the counter and one operand to the return stack. Its test retrieves them both. A zero flag exits before the first exchange. The subtraction sees the values left by that test. Try `kforth check tests/fixtures/bad-loop.kf` to see what the checker reports when a word tries to repeat with an extra saved value.

</details>

### Counting through a call

In a fresh REPL, predict the two answers. Explain why 88 never contributes to either count.

```forth
: measure-depth ( i32 -- i32 ) depth nip ;
: middle ( i32 -- i32 ) 41 swap measure-depth nip ;
: outside ( i32 -- i32 ) 88 >r 7 swap middle nip r> drop ;
5 outside
clear
99 5 outside
```

<details><summary>Inspect the caller's contribution</summary>

The answers are `[ 3 ]` and `[ 99, 4 ]`. At the first `depth`, the logical data stack holds 7, 41 and 5. The second call also has 99 below them. The 88 is on a private return stack. The three `nip` operations each discard one value below the result as the calls return.

In a conventional Forth, `depth` can count a physical data stack. Direct Wasm uses locals. The checker records the number of local data values below a call's arguments. Words that need `depth` pass that count plus their own caller's contribution to the next internal call. When JavaScript calls an export, its wrapper supplies zero for the unseen caller. The host still passes just the declared arguments.

The [depth fixture](../../tests/fixtures/direct-depth.kf) includes an exported helper called from inside a loop. Compare `probe-loop(3)` with `total()`. The first call observes depth 2 three times, returning 6. In `total`, an earlier 3 stays below the loop. Each query now yields 3, so the final sum is 3 + 9 = 12.

</details>

Try T30, D30, R30 and W30 in the [public prompts](practice.jsonl) before opening the [answer key](checks.md#phase-16--loops-and-depth).

## 73 · Which word does execute call?

[ADV-BACKEND-009](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-009.md) links generated words, imported modules and concrete integer specializations. Start with [dispatch.kf](../../examples/dispatch.kf) in a fresh REPL. Predict what `execute` will find on the stack for each flag.

```forth
define: adder ( i32 -- i32 ) param + ;
[ 6 7 * ] make adder add-42
2 make adder add-2
: dispatch ( i32 -- i32 )
    1 swap IF ' add-42 ELSE ' add-2 THEN execute ;
0 dispatch
clear
1 dispatch
```

<details><summary>Separate the recipe, the stack effect and the selected word</summary>

`make` produces two words at check time. Each consumes one integer and returns one integer. The tick quotes a particular word. It leaves an execution token on the stack. Here `xt(name)` is trace notation.

| Step | Flag 0 | Flag 1 |
| --- | --- | --- |
| After `1 swap` | `[ 1, 0 ]` | `[ 1, 1 ]` |
| After `THEN` | `[ 1, xt(add-2) ]` | `[ 1, xt(add-42) ]` |
| After `execute` | `[ 3 ]` | `[ 43 ]` |

The [checker](../../src/checker/mod.rs) uses one effect identity for both tokens so the branches can join. The token still needs the selected word's own identity. Using the shared effect as the target would give 43 twice.

A traditional Forth can use an address as an execution token. Here `9 execute` is rejected. The compiler only permits quoted words with the correct effect from the current body. A token can travel through `swap`, `dup` or the return stack without becoming a plain integer.

</details>

Now run the example from the repository root with the updated CLI and Node. Predict which functions the browser can see.

```sh
module=$(kforth build examples/dispatch.kf --target wasm-direct)
node - "$module" <<'JS'
const bytes = require("node:fs").readFileSync(process.argv[2])
const {exports: words} = new WebAssembly.Instance(new WebAssembly.Module(bytes))
console.log(Object.keys(words).join(", "))
console.log(words.dispatch(0), words.dispatch(1), words.dispatch(-7))
JS
```

<details><summary>Match each checked name to the emitted module</summary>

Only `dispatch` is public. The calls return 3, 43 and 43. The direct compiler assigns these indices for this file.

| Name | Checked word ID | Wasm function index |
| --- | ---: | ---: |
| `adder` | 0 | No runtime body |
| `add-42` | 1 | 0 |
| `add-2` | 2 | 1 |
| `dispatch` | 3 | 2 |
| `main` | 4 | 3 |
| Public `dispatch` wrapper | — | 4 |

The wrapper starts the caller depth at zero. The [linker](../../src/backend/direct.rs) assigns all function indices before emitting any calls. This also handles concrete generic instances that come after their callers in the checked module.

To see the risk, imagine a template followed by `inc`, `dec` and a public word calling `inc`. Checked ID 1 identifies `inc`, while Wasm function 1 implements `dec`. Both accept one integer. A module that directly calls index 1 can pass Wasm validation yet return 4 for input 5. The correct result is 6.

</details>

### Same name, different modules

Open [direct-link.kf](../../tests/fixtures/direct-link.kf). Both modules define a private generic `pick-one`. The left one drops the top item. The right one removes the item just below it. Change the build command above to use that file and replace the two `console.log` lines with this one.

```js
console.log(words["select-pair"](3, 7, 1), words["select-pair"](3, 7, 0))
```

<details><summary>Check the specialization and visibility rules</summary>

The answers are 3 and 7. The checker specializes each generic using its qualified identity and concrete argument types. Neither private instance appears in the host exports. Both calls reach the right implementation even though the names and signatures coincide.

Try `kforth check tests/fixtures/bad-private.kf` and `kforth check tests/fixtures/bad-token.kf`. The first tries to quote a private helper through an import. The second tries to execute an integer. Both fail before Wasm emission. The [direct compiler tests](../../tests/direct.rs) also inspect the emitted calls to catch an unquoted or incompatible target.

</details>

Try T31, D31, R31 and W31 in the [public prompts](practice.jsonl) before opening the [answer key](checks.md#phase-16--linking-and-tokens).

## 74 · When does output become visible?

[ADV-BACKEND-010](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-010.md) gives direct Wasm the [compiled output interface](../tech-direction/prototype-contract.md#phase-6e-output). Can an export return 7, print 7 and leave only one integer on the stack? Predict the bytes before running this in a fresh REPL.

```forth
7 dup . cr
.s
```

<details><summary>Follow the last three bytes of report</summary>

| After | Data stack | Bytes written in hex |
| --- | --- | --- |
| `7 dup` | `[ 7, 7 ]` | None |
| `.` | `[ 7 ]` | `37 20` |
| `cr` | `[ 7 ]` | `37 20 0a` |

The checker knows that `.` consumes one integer. At runtime it writes decimal digits followed by a space. The second line inspects the surviving 7. A traditional Forth console can display each character immediately. Here a failed call publishes no text.

In [format.kf](../../examples/format.kf), `report` calls `gap` twice before those final three bytes. Even though `gap` is exported, the internal calls go straight to its body. All three portions share one buffer. A host call starts a fresh buffer.

</details>

### See a trap on the same instance

Build both examples with the updated CLI from the repository root. Read each result and its text separately. Predict what `quiet` will publish after `risky(0)` has written an X and trapped on division by zero.

```sh
format=$(kforth build examples/format.kf --target wasm-direct)
output=$(kforth build tests/fixtures/output.kf --target wasm-direct)
node - "$format" "$output" <<'JS'
const fs = require("node:fs")
function load(file) {
  return new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports
}
function run(words, name, ...args) {
  let result
  try { result = words[name](...args) }
  catch (error) {
    if (!(error instanceof WebAssembly.RuntimeError)) throw error
    result = "trap"
  }
  const p = words.__kf_output_ptr(), n = words.__kf_output_len()
  const bytes = new Uint8Array(words.memory.buffer, p, n)
  console.log(name, result, p, n, JSON.stringify(Buffer.from(bytes).toString("utf8")))
}
run(load(process.argv[2]), "report")
const words = load(process.argv[3])
run(words, "letter")
run(words, "risky", 0)
run(words, "quiet")
run(words, "risky", 2)
JS
```

<details><summary>Inspect the published bytes and recovery</summary>

| Call | Result | Byte count | Text |
| --- | --- | ---: | --- |
| `report()` | 7 | 12 | `"A   B\nAB\n7 \n"` |
| `letter()` | 7 | 2 | `"A\n"` |
| `risky(0)` | Trap | 0 | `""` |
| `quiet()` | 9 | 0 | `""` |
| `risky(2)` | 4 | 1 | `"X"` |

The [host wrapper](../../src/backend/direct.rs) clears both counts at entry. The [byte writer](../../src/backend/direct/output.rs) advances `WRITTEN`. A normal return copies that count to `PUBLISHED` while leaving the result in place. A trap skips the copy. Both getters return zero when the published count is zero. Read a fresh view each time. Copy any bytes you need to keep.

Why test both `risky(0)` and `quiet()`? If the old published length survives the trap, the host could read an X followed by the newline from `letter`. If only the write count survives, the trap could look correct and the next silent call could publish X. Inspect each call before continuing.

Try the sequence with `--target wasm`. Both builds agree on results and bytes. A nonzero address can differ. The host must use the getters. Raw memory can still contain an interrupted write.

</details>

### Fit one more character

In [output.kf](../../tests/fixtures/output.kf), `suffix` accepts a scalar and a space count. Predict `suffix(128578, 8188)` and `suffix(128578, 8189)`. Replace the last four calls in the Node example with these lines.

```js
for (const spaces of [8188, 8189]) {
  try { words.suffix(128578, spaces) }
  catch (error) { if (!(error instanceof WebAssembly.RuntimeError)) throw error }
  console.log(spaces, words.__kf_output_ptr(), words.__kf_output_len())
}
```

<details><summary>Count bytes at the boundary</summary>

The smiley uses four UTF-8 bytes, `f0 9f 99 82`. The first call fills all 8,192 bytes. The second needs one more byte, traps and leaves both getters at zero. Growing Wasm memory cannot change this limit. Compare the [host tests](../../tests/hosts.py) for `padded`, where the final space after a number can cause the same failure.

</details>

Try T32, D32, R32 and W32 in the [public prompts](practice.jsonl) before opening the [answer key](checks.md#phase-16--publishing-output).

## 75 · What survives a failed write?

[ADV-BACKEND-011](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-011.md) gives a direct Wasm instance its own [typed storage](../tech-direction/storage.md#direct-wasm-transactions). Start with an alias in a fresh REPL. Predict what the last `@` reads.

```forth
3 variable n
n dup >r @ 1+ r@ ! r> @
```

<details><summary>Follow the two copies of the location</summary>

| After | Data stack | Return stack | Cell |
| --- | --- | --- | ---: |
| `n dup >r` | `[ n ]` | `[ n ]` | 3 |
| `@ 1+` | `[ 4 ]` | `[ n ]` | 3 |
| `r@ !` | `[ ]` | `[ n ]` | 4 |
| `r> @` | `[ 4 ]` | `[ ]` | 4 |

Both copies name one cell. Traditional Forth lets you use addresses as numbers. Here `n 1+` fails checking. With a named buffer, you can copy the location but only one `take-buffer` can move out its owner. A second take before replacement fails at runtime.

</details>

### Make the first write succeed and the second fail

Open [retained.kf](../../tests/fixtures/retained.kf). The word `observe` returns `100 × n + data[3]`. It puts the owner back after reading it. The word `update` saves its argument on the return stack, increments `n` and makes two writes.

```forth
export : update ( i32 -- i32 )
    >R n @ 1+ n !
    data take-buffer &mut 3 n @ b! &mut R> 1 b! data !
    observe ;
```

Build the whole file from the repository root. Which value will `observe` report after the trap? Predict the answer for the other instance too.

```sh
module=$(kforth build tests/fixtures/retained.kf --target wasm-direct)
node - "$module" <<'JS'
const bytes = require("node:fs").readFileSync(process.argv[2])
const compiled = new WebAssembly.Module(bytes)
const fresh = () => new WebAssembly.Instance(compiled).exports
const a = fresh(), b = fresh()
console.log(a.observe(), a.update(0))
try { a.update(4) } catch (error) {
  if (!(error instanceof WebAssembly.RuntimeError)) throw error
  console.log("trap")
}
console.log(a.observe(), b.observe(), a.update(1))
JS
```

<details><summary>Separate the tentative writes from the committed bytes</summary>

| Step in instance A | Tentative n | Tentative bytes | Committed observation |
| --- | ---: | --- | ---: |
| Initial | 3 | `[0,0,0,0]` | 300 |
| `update(0)` returns | 4 | `[1,0,0,4]` | 404 |
| First write in `update(4)` | 5 | `[1,0,0,5]` | 404 |
| Index 4 traps | — | Discarded | 404 |
| `update(1)` returns | 5 | `[1,1,0,5]` | 505 |

The lines are `300 404`, `trap` and `404 300 505`. The argument chooses where to put 1. The first write always uses index 3. Instance B keeps its initial values. Try replacing `update(1)` with `update(3)`. The two writes now target the same byte, so the final result is 501.

The [direct writer](../../src/backend/direct/storage.rs) copies the original bytes on the first write. The [wrapper](../../src/backend/direct.rs) commits only after the word returns and all retained owners fit. A trap skips that step. A result of 405 after the trap would tell you that the cell rolled back but the byte changed.

</details>

### Two ways to run out of space

Build [storage-work.kf](../../tests/fixtures/storage-work.kf) instead. Replace the JavaScript from `const a =` onward with these lines. Watch the text length immediately after each call.

```js
const a = fresh()
for (const [name, ...args] of [["budget",0], ["budget",1], ["overflow"], ["status"]]) {
  let result
  try { result = a[name](...args) }
  catch (error) {
    if (!(error instanceof WebAssembly.RuntimeError)) throw error
    result = "trap"
  }
  console.log(name, result, a.__kf_output_len())
}
```

<details><summary>Check work, retention and output separately</summary>

`budget(0)` returns 101 and prints `"1 "`. Its first write copies 1 MiB. A fresh buffer and two clones spend the remaining 3 MiB. Dropping them frees their owners without refunding the work. `budget(1)` needs one extra byte. It traps.

`overflow()` stays within the work limit but tries to keep 2 MiB plus one byte in named slots. It traps during commit. Both traps leave the published length at zero. The final `status()` returns 101 with no output. Run both examples again with `--target wasm` to compare the Rust implementation.

</details>

Try T33, D33, R33 and W33 in the [public prompts](practice.jsonl) before opening the [answer key](checks.md#phase-16--storage-and-rollback).

## 76 · What moves when a string grows?

Predict the final number. Count the bytes in each string before you run the three lines in a fresh REPL.

```forth
"é" string
& len
>r &mut "🙂" push & len nip r> +
```

<details>
<summary>Check the stacks</summary>

The first `len` consumes the shared loan and leaves `[ String("é"), 2 ]`. The return stack saves 2. Now `&mut` can lend the owner exclusively to `push`. The new string holds six UTF-8 bytes. The second `len` leaves the owner and 6, `nip` drops the owner, and `r> +` gives **8**. Counting visible characters would give 3.

Try `"é" string & swap &mut "!" push` in a fresh session. The checker still sees the shared loan underneath the owner. Moving the owner to the top cannot end that loan. Replace `swap` with `drop` to end it before `&mut`.

</details>

### Follow one handle

In a Forth with raw addresses you might keep an address and count on the stack. In knotforth the checker assigns each value an ID local to its word. The [direct emitter](../../src/backend/direct.rs) uses that ID as the Wasm local index. Several locals can hold the same descriptor address. Only the checked owner can release it.

Here are the actual IDs from [text.kf](../../examples/text.kf). Let H stand for the runtime handle and write the stack with its top on the right.

| After | Checked stack in `message_size` | What changes at runtime |
| --- | --- | --- |
| `"Hi" string` | owner 1 | Literal 0 supplies two bytes. H points to a descriptor with length 2 and capacity 2. |
| `greet` | owner 2 | The call moves H into local 0 of `greet`. Its `append` copies the prefix into a larger allocation, adds `!` and returns H. The length is 3 and capacity is 4. |
| `&mut "?"` | owner 2, exclusive loan 3, literal 4 | Locals 2 and 3 both hold H. Only the loan permits mutation. |
| `push` | owner 2 | The last byte fits. The loan ends and H now describes `Hi!?`. |
| `& len` | owner 2, integer 6 | Shared loan 5 reads length 4. Local 6 holds that number. |
| `swap drop` | integer 6 | The owner releases H for reuse within this call. The host gets 4. |

A move keeps H. A `clone` must give the second owner its own descriptor and bytes. A length test alone can miss a failed prefix copy. In a deliberately broken compiler, the six-byte result still had length 6 but the expected `é🙂` bytes were absent.

### Try two owners and a failed call

Use the release CLI on your path and Node. Predict `independent()` by reading [the fixture](../../tests/fixtures/direct-strings.kf). Then decide which value [the saved cell](../../tests/fixtures/text-work.kf) will hold after the larger call.

```sh
a=$(kforth build tests/fixtures/direct-strings.kf --target wasm-direct)
b=$(kforth build tests/fixtures/text-work.kf --target wasm-direct)
node - "$a" "$b" <<'JS'
const load = path => new WebAssembly.Instance(
  new WebAssembly.Module(require("node:fs").readFileSync(path))
).exports
const [s,t] = process.argv.slice(2).map(load)
console.log(s["utf8-nip"](), s.independent(), s.choice(1), s.choice(0))
for (const n of [65536, 65537, 1]) {
  let answer
  try { answer = t.grow(n) }
  catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e
    answer = "trap"
  }
  const published = t.__kf_output_len()
  console.log(n, answer, published, t.current())
}
JS
```

<details>
<summary>Reveal the results and try the other backend</summary>

```text
2 26 6 8
65536 2097152 1 65536
65537 trap 0 65536
1 32 1 1
```

The original `é` has two bytes. Extending its clone with `🙂` yields six, so the fixture computes `2 × 10 + 6`. The two branches pass a two-byte or four-byte owner through a quoted word that adds four bytes.

Each iteration spends 32 bytes to execute a literal and 32 more to append it. Exactly 65,536 iterations spend 4 MiB of text work. The next iteration traps. No output becomes visible and the earlier cell survives. Read the output length **before** calling `current`, since each export starts a new call. A small retry succeeds.

Change both builds to `--target wasm`. The ordinary Rust-backed export has no text meter. Its third row reads `65537 2097184 1 65537`. Both routes still enforce the same source ownership rules. See the [allocation rules](../tech-direction/storage.md#direct-wasm-strings).

</details>

Try T34, D34, R34 and W34 in the [practice set](practice.jsonl) before opening the [answers](checks.md#phase-16--strings-and-loans).

## 77 · How many stack items is a record?

Try this in a fresh REPL. Predict what `depth` will count, then predict the final stack.

```forth
record: Point ( x i32 y i32 ) ;
record: Label ( at Point text String ) ;
3 7 Point "hé" string Label
depth >r & Label.at Point.y swap Label.text & len nip + r>
```

<details>
<summary>Check the two stacks</summary>

Keep the last line together. Ending the submission just after `Point.y` fails because the return stack still holds a saved value. Each REPL submission must restore it.

`depth` sees one label. The return stack saves 1. The shared loan copies the point, then `Point.y` produces 7. The label still owns the text. `swap Label.text` consumes that label and moves out its string. The UTF-8 length is 3. Adding 7 and 3 and restoring the saved depth leaves **`[ 10, 1 ]`**.

Try `3 7 Point "hé" string Label & Label.text`. The checker refuses to move owned text through a shared loan. Remove `&` if you want to consume the label. A conventional Forth program might pass the address of a structure and read at an offset. Here the type and the kind of access determine which operation is legal.

</details>

### Follow the fields in `score`

In [records.kf](../../examples/records.kf), `digits` computes `10 × x + y`. It can duplicate a point because both coordinates are copyable. Duplicating a label would also duplicate the right to release its string.

The [emitter](../../src/backend/direct/records.rs) gives a label three private Wasm locals for x, y and a string handle H. The checker still gives it one ID. This trace uses the actual IDs in `score` for inputs 3 and 7.

| After | Data stack | What the compiler knows |
| --- | --- | --- |
| `Point "hé" string Label` | `Label(3,7,H)` | Value 5 owns the label. H refers to the bytes `68 C3 A9`. |
| `& Label.at` | `Label(3,7,H) Point(3,7)` | Loan 6 ends and value 7 holds a copy of the first two fields. |
| `digits` | `Label(3,7,H) 37` | Value 8 holds 37. The label remains intact across the call. |
| `swap Label.text` | `37 H` | Selecting the last field consumes value 5 and moves H to value 9. |
| `& len nip +` | `40` | Loan 10 reads the byte count. `nip` releases the string. Value 12 holds the sum. |

Selecting a field from an owner discards its siblings. If a sibling owns text, the compiler releases that handle too. `Label.*` moves **all** fields onto the stack in declaration order. The shared form `& Label.at` keeps the entire label alive.

### What crosses a private call?

Wasm MVP allows one result. In this backend the first field travels as the normal integer result. Any remaining fields travel in private globals that the caller immediately copies to locals. The same convention carries extra input fields into the callee. A later call can overwrite those globals. The [route example](../../tests/fixtures/direct-records.kf) constructs `Pair(3,7)`, constructs and drops `Pair(8,9)`, then calls the selected word through `execute`. Predict which pair it will see.

```sh
a=$(kforth build examples/records.kf --target wasm-direct)
b=$(kforth build examples/generics.kf --target wasm-direct)
c=$(kforth build tests/fixtures/direct-records.kf --target wasm-direct)
node - "$a" "$b" "$c" <<'JS'
const load = path => new WebAssembly.Instance(
  new WebAssembly.Module(require("node:fs").readFileSync(path))
).exports
const [r,g,p] = process.argv.slice(2).map(load)
console.log(r.pack(3,7), r.score(3,7), g.measure(37))
console.log(p.route(1), p.route(0), p["level-pairs"]())
console.log([0,1,2].map(n => p["cycle-pairs"](n)).join(" "))
JS
```

<details>
<summary>Compare the calls and diagnose two broken builds</summary>

```text
37 40 42
73 37 2
1234 3412 1234
```

The [generic example](../../examples/generics.kf) uses `keep` with an integer and a different, one-field `Label`. The [checker](../../src/checker/generic.rs) builds a private body for each concrete input list and reuses it at later matching calls. Both representations fit one `i32`. Only one owns a string. The five bytes of `café` turn 37 into 42.

The chosen word receives 3 and 7. Reversing them gives 73. Preserving them gives 37. The depth probe counts two pairs. The loop exchanges two complete records per iteration. A broken compiler that restored the fields in forward order gave 4321 after one trip, yet still produced 1234 after two. Always try an odd count too.

In another faulty build, omitting the input transfer before `execute` gave 93 and 39. The 9 belonged to the discarded pair. The first pair's 7 was still safe in a local but the selected function read the wrong global. Change `8 9 Pair drop` to `8 5 Pair drop` in a copy. Both correct answers should stay the same.

Rebuild all three files with `--target wasm` to compare the Rust route. For a library exercise, build [combined.kf](../../examples/library/combined.kf) and [difference.kf](../../examples/library/difference.kf) with `--lib examples/library/triple.kf --lib examples/library/double.kf --lib examples/library/base.kf`. At 4 the exports return 20 and 4. Both modules use the same `Base::Factor`. The checker refuses to pass `A::Tag` as `B::Tag` even if the fields match exactly.

</details>

Try T35, D35, R35 and W35 in the [practice set](practice.jsonl) before opening the [answers](checks.md#phase-16--records-and-specializations).

## 78 · What crosses the binding boundary?

Predict both stacks before running these lines in the REPL. Does reading a checksum consume the string? Which image changes?

```forth
"é" string & crc32 >r & len nip r> swap
clear
sample clone grayscale &mut invert & 0 0 red nip swap & 0 0 red nip
```

<details>
<summary>Follow the owners</summary>

The first line gives **`[ 235179326, 2 ]`**. The shared loan ends at `crc32`. The owner can lend its two UTF-8 bytes, `C3 A9`, to `len`. The return stack temporarily holds the checksum. `nip` then discards the owner and `r> swap` leaves the two integers in the requested order.

The last line gives **`[ 178, 255 ]`**. The top of the stack is on the right.

| After | Data stack | Effect on the first pixel |
| --- | --- | --- |
| `sample clone` | original, copy | Both start at `FF 00 00 FF`. |
| `grayscale` | original, filtered copy | Moving the copy through the filter gives `4D 4D 4D FF`. |
| `&mut invert` | original, filtered copy | The exclusive loan changes RGB to `B2 B2 B2`. Alpha stays `FF`. |
| `& 0 0 red nip` | original, 178 | The shared read finishes. The copy is dropped. |
| `swap & 0 0 red nip` | 178, 255 | The original is still red. Both owners are now gone. |

Try changing `clone` to `dup`. knotforth rejects the implicit copy of an owner. Removing `&mut` also fails. The same spelling `invert` on a number instead flips every bit, so `0 invert` gives −1.

</details>

### Where does Rust run?

With `--target wasm`, Rust compiles a program that calls the reviewed wrappers. With `--target wasm-direct`, the installed compiler recognizes the same checked operations and writes private Wasm functions for them. Your browser runs those functions. A program can use the seven [registered operations](../tech-direction/rust-bindings.md#direct-wasm-helpers). Writing the name of another Rust function in the source grants no access to it.

### Run a checksum and recover from an invalid pixel

From the repository root, use the installed CLI and Node. Predict the saved cell after the second read. Pay attention to the x coordinate of 256.

```sh
a=$(kforth build examples/checksum.kf --target wasm-direct)
b=$(kforth build tests/fixtures/binding-work.kf --target wasm-direct)
node - "$a" "$b" <<'JS'
function load(path) {
  const module = new WebAssembly.Module(require("node:fs").readFileSync(path))
  console.log("imports", WebAssembly.Module.imports(module).length)
  return new WebAssembly.Instance(module).exports
}
const [c,p] = process.argv.slice(2).map(load)
console.log(c.ascii(), c.empty(), c.accent(), c.reuse())
for (const [x,y] of [[128,127], [256,0], [0,0]]) {
  let value
  try { value = p["read-pixel"](x,y) }
  catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e
    value = "trap"
  }
  console.log(value, p.__kf_output_len(), p.current())
}
JS
```

<details>
<summary>Reveal the output and the counterexample</summary>

```text
imports 0
imports 0
-873187034 0 235179326 9
255 1 127
trap 0 127
0 1 0
```

[The checksum program](../../examples/checksum.kf) reads exactly the bytes of `123456789`. CRC-32/ISO-HDLC gives `CBF43926`. Read those same 32 bits as a signed integer and you get −873187034. The final 9 is the byte count after a checksum read.

[The pixel program](../../tests/fixtures/binding-work.kf) stages y in a cell, emits A, inverts the image and reads the requested pixel. Each row reports the result, published byte count and saved cell. The middle attempt traps. Its output stays hidden, the cell still holds 127 and the next call succeeds. Read the output length before `current()` because the latter starts another export.

A flat address alone cannot check a two-dimensional coordinate. Pixel (256,0) would have the same byte offset as (0,1). Check x and y separately before multiplying. A successful memory load at that offset would silently return a different pixel and commit the wrong cell.

Repeat with both builds changed to `--target wasm`. The rows agree. To explore a difference, try `p.filters(63)` and `p.filters(64)`. A sample and 63 inversions spend exactly 16 MiB of direct image work. The next inversion traps on the direct route. Ordinary Rust-backed Wasm has no equivalent meter.

</details>

Try T36, D36, R36 and W36 in the [practice set](practice.jsonl) before opening the [answers](checks.md#phase-16--portable-bindings).

## 79 · When is a task finished?

Predict both results. In the REPL enter the following three lines separately. The top of the stack is on the right.

```forth
: square ( i32 -- i32 ) dup * ;
10 ' square spawn 20 ' square spawn join swap join swap -
10 ' square spawn >r 20 ' square spawn r> join swap join -
```

<details>
<summary>Trace the two handles</summary>

Each line with `spawn` adds −300 to the stack. Call the two handles H10 and H20 on paper. These are labels for this trace. A program cannot make a handle out of an integer.

| First calculation | Parent data | Live jobs |
| --- | --- | --- |
| `10 ' square spawn` | H10 | 1 |
| `20 ' square spawn` | H10, H20 | 2 |
| `join` | H10, 400 | 1 |
| `swap join` | 400, 100 | 0 |
| `swap -` | −300 | 0 |

The other calculation parks H10 on the return stack. After `r> join` the data stack holds H20, 100. Now `swap join` gives 100, 400. The subtraction needs no extra swap. Remove the last `swap` from the first calculation and its answer becomes +300. Addition would hide the error.

</details>

### What protects the parent?

A traditional Forth stack shuffle can copy a cell. In knotforth the checker knows which stack positions carry obligations. `dup` on a task would create two claims on one result. `drop` would abandon it. Both fail during checking. You can move the handle to the return stack and recover it exactly once.

The [direct scheduler](../../src/backend/direct/tasks.rs) runs a worker inside `spawn` on the same thread. Its private stack starts with one input. The calculation can finish while the parent still owes a `join`. For a record answer, every field stays in the handle's locals until the parent takes it. Two jobs may return different records of the same type without overwriting each other.

### Try one extra step

From the repository root, run this with the updated CLI and Node. Predict whether `one-more` succeeds when `steps` does. The last three lines of output each show the worker call's result, the number of published bytes and the saved cell.

```sh
a=$(kforth build tests/fixtures/direct-tasks.kf --target wasm-direct)
b=$(kforth build tests/fixtures/task-work.kf --target wasm-direct)
node - "$a" "$b" <<'JS'
const fs = require("node:fs")
const load = path => new WebAssembly.Instance(
  new WebAssembly.Module(fs.readFileSync(path))).exports
const p = load(process.argv[2]), w = load(process.argv[3])
function call(name, n) {
  try { return w[name](n) }
  catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e
    return "trap"
  }
}
console.log(p.total(), p.difference(), p.first())
console.log(call("steps", 9999), call("one-more", 9999))
console.log(call("live", 0), call("live", 1), call("live", 0))
for (const n of [4, 0, 3]) {
  console.log(call("risky", n), w.__kf_output_len(), w.current())
}
JS
```

<details>
<summary>Check the output and account for every step</summary>

```text
500 -300 -300
0 trap
0 trap 0
3 1 4
trap 0 4
4 1 3
```

In [the work fixture](../../tests/fixtures/task-work.kf), `count` spends one step entering `begin`. Each trip executes `1- dup 0=` and the exit test. Every trip except the last also takes a back edge. For positive n that costs `1 + 4n + (n − 1) = 5n`. The parent spends ten steps. Two workers counting down from 9,999 cost 99,990 more. The call through `one-more` adds one instruction. Calling an exported word internally keeps the parent's budget.

`live(0)` starts eight workers, then joins them. `live(1)` attempts a ninth before joining any. A trap discards all eight handles and the next call can use eight slots again.

`risky` tries to save its argument and emit A. A second worker divides 12 by the argument. At zero the call traps. No output is published and the cell still holds 4. The final call succeeds and saves 3. Read the output count before calling `current()` because that starts another export.

Repeat with `--target wasm` in both commands. Both compiled targets run workers inline. The native implementation can use two threads. The [concurrency guide](../tech-direction/safe-concurrency.md#direct-wasm-tasks) explains what the targets share.

</details>

Try T37, D37, R37 and W37 in the [practice set](practice.jsonl) before opening the [answers](checks.md#phase-16--scoped-tasks).

## 80 · When can a send finish?

A channel has room for one message. How can this program send 7 before it receives 3? Predict the order, then try the line in a fresh REPL.

```forth
3 channel 7 send >r recv swap r> join close recv swap close
```

<details>
<summary>Follow the slot and the waiting send</summary>

R stands for the receiver, S for the sender and H for the send handle. These are labels for the trace. The top of each stack is on the right.

| After | Data | Return | Slot | Waiting message |
| --- | --- | --- | --- | --- |
| `3 channel` | R, S | | 3 | |
| `7 send >r` | R | H | 3 | 7 |
| `recv` | R, 3 | H | 7 | |
| `swap r> join` | 3, R, S | | 7 | |
| `close` | 3, R | | 7 | |
| `recv swap close` | 3, 7 | | | |

The first `recv` makes room and immediately moves 7 into the slot. The sender can now finish. `join` recovers S. Closing S leaves 7 available for R to read. The final stack is `[ 3, 7 ]`.

Try `3 channel 7 send join close close`. The checker can account for both endpoints, but the join would wait for the very same frame to make space. The REPL reports deadlock and keeps the earlier stack. A compiled Wasm call traps immediately.

</details>

### Which part can the compiler prove?

In a traditional Forth program a handle might look like any other cell. Here the checker tracks a distinct type for each endpoint and for a send in progress. `dup` on any of them fails. The [direct emitter](../../src/backend/direct/channels.rs) still needs the current slot state at runtime. For example, closing R while 7 waits cancels the send. Closing R after the first receive discards 7, but the completed send can still be joined.

### Read the evidence from Wasm

Use the installed CLI and Node from the repository root. Predict `sizes()` from [the original example](../../examples/tasks.kf) before running it. For each attempted call in the loop, the three columns give the result, published byte count and saved cell.

```sh
a=$(kforth build examples/tasks.kf --target wasm-direct)
b=$(kforth build tests/fixtures/channel-work.kf --target wasm-direct)
node - "$a" "$b" <<'JS'
const fs = require("node:fs")
const load = path => new WebAssembly.Instance(
  new WebAssembly.Module(fs.readFileSync(path))).exports
const p = load(process.argv[2]), w = load(process.argv[3])
console.log(p.total(), p.difference(), p.ordered(), p.sizes())
for (const [word, ...args] of [["good",7], ["blocked"], ["cancelled"], ["empty"], ["good",9]]) {
  let result
  try { result = w[word](...args) }
  catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e
    result = "trap"
  }
  console.log(result, w.__kf_output_len(), w.current())
}
JS
```

<details>
<summary>Check delivery order and recovery</summary>

```text
500 -300 -300 34
7 1 7
trap 0 7
trap 0 7
trap 0 7
9 1 9
```

In `ordered` the first worker owes 100 and the second owes 400. Receiving them in that order gives 100 − 400. In `sizes` the first message is the result of a worker echoing a note containing `"one"`. The second carries `"four"` directly. Their UTF-8 lengths are 3 and 4. The final `swap 10 * +` computes 3 × 10 + 4 = 34.

The [work fixture](../../tests/fixtures/channel-work.kf) stages an A and a cell update before each failing operation. A blocked join, a cancelled send and an empty receive all leave zero published bytes and the last successful value, 7. Read the byte count before `current()` starts a new call. The final call publishes A and saves 9. Repeat with `--target wasm` in both commands to compare the Rust implementation.

</details>

Try T38, D38, R38 and W38 in the [practice set](practice.jsonl) before opening the [answers](checks.md#phase-16--channels).

## 81 · Can two compilers agree and still be wrong?

Predict the return value, printed byte and saved number after each call to `attempt` with 2, 0 and 4. The same instance handles all three calls.

```forth
5 variable saved
export : attempt ( i32 -- i32 )
    dup saved ! 65 emit 8 swap / ;
export : current ( -- i32 ) saved @ ;
: main ( -- i32 ) 2 attempt ;
```

The checker knows that `!` receives an integer and its cell and that `/` consumes two integers. Both operands have the same type. A reversed division can still pass checking. The checker also cannot infer whether you meant to save the argument or the quotient.

### Run the experiment

Save the program as `lesson.kf`. From the repository root with Node and knotforth installed, run the following in a POSIX shell.

```sh
for target in wasm wasm-direct
do
  module=$(kforth build lesson.kf --target "$target") || exit 1
  node - "$module" "$target" <<'JS'
const bytes = require("node:fs").readFileSync(process.argv[2])
const mod = new WebAssembly.Module(bytes)
const fresh = () => new WebAssembly.Instance(mod).exports
const e = fresh()
for (const n of [2, 0, 4]) {
  let answer
  try { answer = e.attempt(n) }
  catch (err) {
    if (!(err instanceof WebAssembly.RuntimeError)) throw err
    answer = "trap"
  }
  const ptr = e.__kf_output_ptr(), len = e.__kf_output_len()
  const output = [...new Uint8Array(e.memory.buffer, ptr, len)]
  if (len === 0 && ptr !== 0) throw Error("stale output pointer")
  console.log(process.argv[3], n, answer, output, e.current(), fresh().current())
}
JS
done
```

Now replace the body of `attempt` with `65 emit 8 swap / dup saved !`. Which column reveals the change? Try reading `current()` before taking the output snapshot too.

<details>
<summary>Worked trace and answer</summary>

For input 2, `dup` leaves `[ 2, 2 ]`. The store consumes one copy and the location. After `65 emit` the pending output contains A and the stack still holds 2. The final three words turn `[ 2 ]` into `[ 2, 8 ]`, `[ 8, 2 ]` and `[ 4 ]`.

| Argument | Return | Output bytes | Saved argument | Saved by changed body | New instance |
| ---: | ---: | --- | ---: | ---: | ---: |
| 2 | 4 | `[65]` | 2 | 4 | 5 |
| 0 | trap | `[]` | 2 | 4 | 5 |
| 4 | 2 | `[65]` | 4 | 2 | 5 |

On zero, the first program attempts to save zero and emit A before dividing. knotforth commits both changes only when the export succeeds. The failure leaves the previous cell intact and publishes no output. This rollback is a knotforth guarantee. A Wasm trap alone does not undo memory writes.

Both compilers also agree on the changed program. The result and output columns are identical across programs. Only a separate expectation for the saved cell exposes the mistake. Calling `current()` starts another export and clears the previous output. Read and copy the bytes first.

</details>

Compare the [small output fixture](../../tests/fixtures/output-trap.kf) with the [state checks after a blocked send](../../tests/fixtures/channel-work.kf). The [coverage report](../evaluations/phase-16.md) shows what the host suite checks independently and where work limits differ.

Try T39, D39, R39 and W39 in the [practice set](practice.jsonl) before opening the [answer key](checks.md#phase-16--testing-two-compilers).

## 82 · Which clock matters?

You press **Build** after editing a word. A friend calls the same word from a saved module. Would a faster compiler help both of you?

A backend takes the checked program and produces runnable code. With `--target wasm`, knotforth writes Rust and Cargo runs the Rust compiler. With `--target wasm-direct`, knotforth writes Wasm itself. Both routes start from the same checked words. A browser or Node then compiles and instantiates the Wasm bytes. Hosting the module on a server is optional.

### Predict the stack and the state

Try this word from [direct-storage.kf](../../tests/fixtures/direct-storage.kf) in a fresh REPL. The rightmost value is on top.

```forth
-3 variable a
9 variable b
: choose ( i32 -- i32 ) IF a ELSE b THEN dup >r @ 1+ r@ ! r> @ ;
1 choose
clear
1 choose 0 choose -1 choose 0 choose
a @ 100 * b @ +
```

What would change if the benchmark created a fresh instance at `clear`? How could you tell if it had reset only the input index?

<details>
<summary>Trace the calls</summary>

The checker knows that both arms leave a cell of the same type. At runtime, 1 selects `a`. After `dup >r` there is a copy of its location on each stack. `@ 1+` leaves −2 on the data stack. `r@ !` writes −2, then `r> @` reads it back. The return stack is empty.

`clear` empties the data stack. The cells still hold −2 and 9. The next four calls leave `[ -1, 10, 0, 11 ]`. The packed state adds another 11 on top. With fresh cells the four calls would leave `[ -2, 10, -1, 11 ]` and the packed value would be −89. The same inputs can legitimately produce different answers depending on earlier calls.

</details>

### Try the decision rule

In a checkout, run the following command. Find the `cells` rows for `coldResult`, `startup` and `batch`. Each shows Rust first, then direct. Divide nanoseconds by 1,000,000 for milliseconds.

```sh
node tests/perf/run.mjs --report docs/evaluations/phase-16-comparison.json
```

Which row would matter after editing the source, which for loading an existing file, and which for a tight loop? Why does just one of the three have a star?

<details>
<summary>Compare with the seven measured rounds</summary>

The cold first-result estimate includes the build. Its median fell from 448.18 to 4.15 ms. The editor could benefit, although loading the compiler itself was outside the clocks. A saved file skips that build. Startup medians were 1.25 and 0.75 ms, but the ranges overlapped. For a million calls the median fell from 56.80 to 39.47 ms. The slowest direct batch took 73.38 ms, exceeding even the slowest Rust batch.

A star requires a median change of at least 20% **and** disjoint ranges. Only the cold estimate clears both tests here. See the [complete results](../evaluations/phase-16-performance.md) for examples where the repeated calls do separate.

</details>

Try T40, D40, R40 and W40 in the [practice set](practice.jsonl) before opening the [answers](checks.md#phase-16--choosing-a-backend).
