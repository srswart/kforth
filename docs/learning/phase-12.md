# Lessons 45–48 · Modules and reusable libraries in kforth v0.10.0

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
