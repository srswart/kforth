# Lessons 37–40 · Compile-time programming in knotforth v0.8.0

Use a fresh REPL for each lesson. Enter one line at a time. The rightmost item is the top of the stack.

## 37. Which stack supplies the input?

```forth
99
[ depth ] constant base
[ 6 7 * ] constant answer
base answer
```

Predict the three cells. Then try `[ answer 1+ ] constant next` and inspect `see next`.

<details>
<summary>Trace definition time and runtime</summary>

The first expression sees an empty stack. It leaves 0. The second goes from `[]` to `[6, 7]` to `[42]`. The [checker](../../src/checker/mod.rs) installs two ordinary constants. Calling them adds 0 and 42 to the caller's 99. The final stack is `[ 99, 0, 42 ]`. The source in `see next` explains where 43 came from.

Try `[ 6 7 ] constant pair`. The definition needs one integer, so the checker rejects both values together. Check `.s` and `see pair`. Compare [the compiled example](../../tests/fixtures/computed.kf) and [the rollback tests](../../tests/metaprogramming.rs).

</details>

## 38. Which number is scale?

```forth
define: affine captures( scale i32 offset i32 ) ( i32 -- i32 )
    param scale * param offset + ;
[ 2 3 ] make affine f
[ 3 2 ] make affine g
4 f 4 g
```

Predict both results. Now find a caller input that makes the two generated words indistinguishable.

<details>
<summary>Check the order with two different inputs</summary>

`[ 2 3 ]` binds scale to the lower cell 2 and offset to 3. The caller supplies 4, so `4 f` becomes `4 2 * 3 +` and gives 11. The second word gives 14. At input 1 both give 5. Try `see f` and `see g` to inspect the captures independently.

`[ 2 ] make affine broken` is short one value. Each declared slot must be used at least once. Each use of `param scale` pushes the same captured integer. The [specializer](../../src/checker/dictionary.rs) inserts literal instructions. Compare [the two-transform fixture](../../tests/fixtures/affine.kf).

</details>

## 39. Does a quotation run inside the brackets?

```forth
define: twice captures( step code( i32 -- i32 ) ) ( i32 -- i32 )
    splice step splice step ;
[ { 1+ } ] make twice plus-two
40 plus-two
```

Replace `1+` with `dup *` and try the new word on 3. What happens if the fragment is just `drop`?

<details>
<summary>Check the fragment, then trace two calls</summary>

The braces give the compiler code with a declared effect. The [quotation checker](../../src/checker/quotation.rs) provides one hypothetical integer and requires one back. The first example calls the same private helper twice, producing 41 and 42. Two squares give 9 then 81. A lone `drop` leaves zero values. The diagnostic points to the closing brace and the new name.

`code( String -- String )` can move an owner through two successive transformations. Each call must return a valid owner for the next. Repeating an instruction sequence never grants permission to duplicate the input. A private helper cannot see the REPL stack or leave a reference alive. Try [these examples and counterexamples](../../tests/metaprogramming.rs).

</details>

## 40. What disappears when the compiler runs?

```forth
compiler: square! ( i32 -- i32 )
    postpone dup postpone * ;
: plus-one ( i32 -- i32 ) square! 1+ ;
6 plus-one
```

Which instructions does `plus-one` contain? Compare this with an ordinary call to a word named square. Try `6 square!` directly in the console.

<details>
<summary>Inspect the instruction sequence</summary>

The compiler word supplies `dup *` to the enclosing definition. For the call on 6, the runtime stack goes from `[ 6 ]` to `[ 6, 6 ]` to `[ 36 ]` to `[ 37 ]`. There is no runtime call to `square!`. A compiler word needs a definition to receive its instructions, so the direct prompt fails.

Try `compiler: bump! ( i32 -- i32 ) literal 5 postpone + ;` and use it inside an ordinary word. The literal runs when the ordinary word runs. `postpone ' inc` can also emit an execution token for an earlier word. Compare the checked operations in [the expansion tests](../../tests/metaprogramming.rs) with [the recipe fixture](../../tests/fixtures/recipe.kf).

</details>

## Put the four ideas together

Choose **Examples → Compile-time code** in the playground. Compare it to [the portable program](../../examples/metaprogramming.kf).

| Step | Compiler | Runtime |
|---|---|---|
| `[ 4 5 * ] constant base` | Installs 20 | Reading base pushes 20 |
| `compiler: double!` | Checks the recipe | No callable entry |
| `[ base { double! } ] make boost lift` | Binds n to 20 and checks the helper containing `dup +` | No multiplication by 4 or 5 |
| `1 lift` | Checks one input and one output | 1 becomes 21 then 42 |

Try the eight v0.8.0 [practice prompts](practice.jsonl) before reading the [answer key](checks.md#phase-10--v080).
