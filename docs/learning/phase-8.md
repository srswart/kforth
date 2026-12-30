# Lessons 29–32 · Defining words, execution tokens and staging in knotforth v0.6.0

Use a fresh `cargo run --locked -- repl` session or **Reset session** in the playground for each lesson. Enter one line at a time unless the exercise calls for the editor. The rightmost item is on top. Predict the result before opening the answer.

## 29. Which number belongs to which word?

```forth
define: adder ( i32 -- i32 ) param + ;
2 make adder add-two
10 make adder add-ten
5 add-two add-ten
```

Predict the result. Try `see add-two` and `see add-ten`. What would change if both words read the last number entered? Create an adder that subtracts four without changing the template.

<details>
<summary>Follow the two captures</summary>

| During checking | Checked body for a future call |
| --- | --- |
| `define: adder` | Push the integer parameter and add it to the input. |
| `2 make adder add-two` | `2 +` |
| `10 make adder add-ten` | `10 +` |

The runtime stack goes from `[ 5 ]` to `[ 7 ]` to `[ 17 ]`. A single mutable parameter shared by both words would give 25. Try `-4 make adder less-four` followed by `clear` and `5 less-four` for 1.

The [parser](../../src/syntax/mod.rs) records the new name and the argument separately. The [checker](../../src/checker/dictionary.rs) copies typed instructions and replaces each parameter in that copy. The declared signature describes the generated word. The captured integer is outside that signature. Unlike a Forth system with an open-ended defining mechanism, this prototype specializes one integer and checks the template before any use. Try `cargo test --test dictionary defining_words`.

</details>

## 30. Can a word travel on the stack?

```forth
: inc ( i32 -- i32 ) 1+ ;
: dec ( i32 -- i32 ) 1- ;
7 41 0 IF ' inc ELSE ' dec THEN
execute
```

What does the stack contain before `execute`? Repeat with a nonzero flag. Now try `: discard ( i32 -- ) drop ;` and substitute `' discard` for `' dec`. Will the checker accept this when the flag is always true?

<details>
<summary>Distinguish a target from its effect</summary>

| After | Data stack |
| --- | --- |
| `7 41 0` | 7, 41, 0 |
| `IF` | 7, 41 |
| `' dec` | 7, 41, token for dec with effect `i32 -- i32` |
| `execute` | 7, 40 |

The nonzero case leaves 7 and 42. Tick quotes the next name. Both alternatives must have the same complete stack effect. `discard` accepts one input but returns nothing. The checker rejects that pair at `THEN` even for a literal flag. Fix it by restoring `dec`.

The [backend](../../src/backend/mod.rs) emits a choice among matching quoted targets. The [interpreter](../../src/runtime/mod.rs) uses the selected checked word. An integer cannot become a token. Indirect calls also respect live loans. Try `cargo test --test dictionary token_checks`.

</details>

## 31. When does the multiplication run?

```forth
define: adder ( i32 -- i32 ) param + ;
100
[ 6 7 * ] make adder add-answer
1 add-answer
```

Predict both remaining integers. Now try the broken declaration `[ 6 7 ] make adder add-product`. Why can't the checker use the top value? Can an earlier helper call `emit` while it is computing a parameter?

<details>
<summary>Separate the checking stack from the interactive stack</summary>

| Step | Staging stack | Interactive stack |
| --- | --- | --- |
| Before the bracket | empty | 100 |
| `6 7` | 6, 7 | 100 |
| `*` | 42 | 100 |
| Capture in `add-answer` | released | 100 |
| `1 add-answer` | inactive | 100, 43 |

Insert `*` before `]` to repair the declaration. Exactly one integer must remain. The generated body contains `42 +`. The [staging checker](../../src/checker/stage.rs) visits every direct call and every quoted target, including untaken alternatives. Output, mutable cells, images, buffers and text are excluded. Once approved, the expression runs with the ordinary arithmetic rules and a shared limit of 4,096 executed instructions per dictionary.

Try `: noisy ( -- i32 ) 65 emit 42 ;` followed by `[ noisy ] make adder hidden`. Expect an error at `emit`, a second location at `hidden`, no A and no new word. Try `cargo test --test dictionary staged_failures`.

</details>

## 32. Did the checker capture the wrong value, or did the runtime pick the wrong word?

Choose **Examples → Defining words** and **Run**, or paste this into the editor.

```forth
define: adder ( i32 -- i32 )
  param + ;
[ 6 7 * ] make adder add-42
2 make adder add-2

: dispatch ( i32 -- i32 )
  1 swap IF ' add-42
  ELSE ' add-2 THEN execute ;

1 dispatch 0 dispatch
```

Change only the false arm to quote `add-42`. Predict the stack. Use the dictionary to diagnose the mistake, repair the code and try a duplicate declaration in the console.

<details>
<summary>Test the captures and the selector independently</summary>

The original gives `[ 43, 3 ]`. The broken selector gives `[ 43, 43 ]`. Search for `add-` or enter `see add-2`. It still reports a capture of 2 from `adder`. Run `clear` and `1 add-42 1 add-2`. If these direct calls still give 43 and 3, both captures are correct.

Restore `ELSE ' add-2` and run again. Try `9 make adder ADD-2` in the console. Case-folded lookup rejects the duplicate. The earlier definition still appears under `see add-2`. After `clear`, `0 dispatch` still gives 3. After `reset`, it is unknown.

In [the portable file](../../examples/dispatch.kf) the exported word accepts the runtime flag. Native and WASI start at `main`. The [host tests](../../tests/hosts.py) exercise each flag, and the [browser tests](../../tests/browser.py) also verify that a failed editor Run preserves the old dictionary.

</details>

Try the eight v0.6.0 [practice prompts](practice.jsonl) before opening the [answer key](checks.md#phase-8--v060). Review the [four advances](../roadmap.md#phase-8) for additional questions.
