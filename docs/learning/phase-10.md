# Lessons 37–40 · Compile-time programming in kforth v0.8.0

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
