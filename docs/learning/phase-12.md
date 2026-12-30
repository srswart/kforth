# Lessons 45–48 · Modules and reusable libraries in knotforth v0.10.0

Start a fresh session for each lesson. The rightmost stack entry is on top.

## 45. Which scale did the checker choose?

```forth
module: Double
  : factor ( -- i32 ) 2 ;
  pub : scale ( i32 -- i32 ) factor * ;
;module
module: Triple
  : factor ( -- i32 ) 3 ;
  pub : scale ( i32 -- i32 ) factor * ;
;module
use: Double
use: Triple
4 Double::scale 4 Triple::scale
```

Predict the stack. Next try `4 scale` on its own. What changes if you reverse the two imports?

<details>
<summary>Trace both calls</summary>

The first call pushes its own factor above 4 and multiplies. That leaves 8. The second call starts with `[ 8, 4 ]`, pushes 3, then leaves `[ 8, 12 ]`. The [resolver](../../src/syntax/modules.rs) finds both public candidates for bare `scale`. The diagnostic names them and the stack stays unchanged. Import order cannot decide an ambiguity.

Some Forth systems search a list of vocabularies and take the first match. Here the checker resolves a spelling at its source location and emits a call to a dictionary index. At runtime no vocabulary search remains. Try `see Double::scale` and read [the complete program](../../examples/modules.kf).

</details>

## 46. Does a token get around privacy?

```forth
module: Tags
  pub record: Tag ( n i32 ) ;
  : digit ( Tag -- i32 ) Tag.n ;
  pub : read ( Tag -- i32 ) digit ;
;module
use: Tags
9 Tags::Tag ' Tags::read execute
```

Predict the result. Now try `' Tags::digit`. Then declare `module: Other pub record: Tag ( n i32 ) ; ;module use: Other` and try `9 Other::Tag Tags::read`.

<details>
<summary>Follow a token to a private helper</summary>

Construction leaves one `Tags::Tag(9)`. Quoting `Tags::read` puts an execution token above it. Executing the token calls the checked word. Its own body has access to `digit`, so the stack ends at `[ 9 ]`. A direct request for the private token fails at the spelling, before any token can be pushed.

The two records share a layout but have distinct qualified types. Convert explicitly with `9 Other::Tag Other::Tag.n Tags::Tag Tags::read`. The public constructor accepts one integer. The checker never treats the two records as interchangeable. See [the tests](../../tests/modules.rs) for a saved token used after a later import.

</details>

## 47. How many copies of Base are there?

Choose **Examples → Modules and libraries**. Open **Libraries** and expand each file. Look for `use: Base` inside both Double and Triple. Close the panel, press **Run**, then try `-3 combined`.

To run the same caller in the terminal, start from the repository root after `cargo build --frozen`.

```sh
d=examples/library
target/debug/kforth repl --lib "$d/triple.kf" --lib "$d/double.kf" --lib "$d/base.kf"
```

Enter the following program. In the browser it is already in the editor.

```forth
use: Double
use: Triple
export : combined ( i32 -- i32 )
  dup Double::scale
  swap Triple::scale + ;
: main ( -- i32 ) 4 combined ;
```

In the terminal enter `main` once. Try `4 2 Base::Factor Base::apply` before and after `use: Base`.

<details>
<summary>Follow the shared dependency and the stack</summary>

The [loader](../../src/libraries.rs) processes Base once. Both consumers refer to its one checked `Base::Factor` type. Each consumer imports Base for its own use. The root must import Base separately to call it directly. A module file can be loaded without its names being in scope.

Inside `combined`, 4 becomes `[ 4, 4 ]`, then `[ 4, 8 ]`, `[ 8, 4 ]` and `[ 8, 12 ]`. The result is 20. The second probe adds −15 above it. Importing Base makes the direct probe return 8. The second [caller](../../examples/library/difference.kf) subtracts twice the input from three times the input, so 4 stays 4.

</details>

## 48. What survives a failed import?

Start the built-in library example again. Run it, then enter this line in the console.

```forth
4 ' Double::scale
```

Open **Libraries**, choose **Remove all**, close the panel and press **Run**. Predict the stack and the error. Enter `execute` in the console. Choose the example again to restore the attached files.

<details>
<summary>Find the point where a new session takes over</summary>

The saved session holds `[ 20, 4, ' Double::scale ( i32 -- i32 ) ]`. The new run reports `root -> Double` because the first requested module is missing. The [session](../../src/repl/mod.rs) keeps the old dictionary and stack. Executing the saved token therefore leaves `[ 20, 8 ]`.

For a different failure, supply two separate files containing `module: A use: B ;module` and `module: B use: A ;module`. The dependency path is `A -> B -> A`. In the shared Base example, the second visit reaches a finished module. In the cycle, the second visit reaches a module still being assembled. See [the library tests](../../tests/libraries.rs).

</details>

Try the eight v0.10.0 [practice prompts](practice.jsonl) before opening the [answer key](checks.md#phase-12--v0100).
