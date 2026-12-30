# Lessons 17–20 · Loops and the return stack in knotforth v0.4.3

Use a fresh [terminal or playground](../development.md#try-a-loop) for each lesson. Read each stack from left to right, with the top on the right. The playground inspector puts the top first. See the [loop rules](../tech-direction/prototype-contract.md#phase-6d-loops) and [four advances](../roadmap.md#phase-6d).

## 17. What can you put aside?

```forth
9 >R R@ depth R> +
```

Predict both stacks after each word. Does `depth` include the saved 9? In a fresh session try `sample & >R drop`. Where is the reference when the checker reports the error?

<details>
<summary>Follow the saved value and the loan</summary>

| After | Data | Return |
| --- | --- | --- |
| `9 >R` | empty | 9 |
| `R@` | 9 | 9 |
| `depth` | 9, 1 | 9 |
| `R>` | 9, 1, 9 | empty |
| `+` | 9, 10 | empty |

`>R` moves a value aside. `R@` copies an integer or static text. `R>` moves the saved value back. In knotforth the return stack is private to the current word or prompt expression. It starts and ends empty. You cannot fetch a caller’s saved value or a machine return address.

The [checker](../../src/checker/mod.rs) tracks one set of loans across two stacks. In `sample & >R drop` the reference is saved and the loan is still active. The diagnostic at `drop` points back to `&`. Try saving the owner instead.

```forth
sample & swap >R width R> drop
```

`width` consumes the reference. The owner can then return and be dropped, leaving 256. Transfers reuse the same value ID. Try `sample >R R@ R> drop` to see why copying an image requires an explicit choice. Run `cargo test --lib return_stack_slots_keep_loan_identity_and_peeks_are_copies`.

</details>

## 18. Where is the sum when the countdown stops?

Enter this definition or choose **Examples → Loops and sums**, press **Run**, then enter `clear` to keep the definition and empty the data stack.

```forth
: sum-to ( i32 -- i32 )
    0 >R
    BEGIN dup 0> WHILE
        dup R> + >R
        1-
    REPEAT
    drop R> ;
```

Predict `0 sum-to`, `3 sum-to` and `77 4 sum-to` separately. What would happen if the last `R>` were missing?

<details>
<summary>Trace zero trips and three trips</summary>

| Point in the call | Data | Return |
| --- | --- | --- |
| Zero input after `0 >R` | 0 | 0 |
| `WHILE` consumes false | 0 | 0 |
| `drop R>` | 0 | empty |
| Fresh input 3 after `0 >R` | 3 | 0 |
| First `dup R> + >R` | 3 | 3 |
| First `1-` | 2 | 3 |
| Second `1-` | 1 | 5 |
| Third `1-` | 0 | 6 |
| `WHILE` consumes false | 0 | 6 |
| `drop R>` | 6 | empty |

The condition tests a copy. The body adds the current value to the saved sum before decrementing it. The caller's 77 survives, giving `[ 77, 10 ]`. Omitting the last restore leaves a saved integer at the end of the word, so the checker rejects the definition before any call runs.

Replace `dup R> + >R` with `R> 1+ >R` in a fresh session. Both versions pass the type checks and agree for 0 and 1. Which input first distinguishes them? For 2 the counter returns 2 and the original returns 3. Compare [the compiled example](../../examples/loops.kf) and `cargo test --test repl loop_example_preserves_the_prefix_and_rejects_a_missing_restore`.

</details>

## 19. Which state reaches the next word?

```forth
0 BEGIN dup 0> WHILE 1- REPEAT
0 BEGIN 1- dup 0<= UNTIL
BEGIN 9 >R 5 0 WHILE drop R> drop REPEAT R>
```

Try each line on an empty stack. How often does each body run? In the last line, why does the checker examine the body even with a literal zero flag?

<details>
<summary>Separate the exit from the path back to BEGIN</summary>

| Line | Body trips | Result | Reason |
| --- | --- | --- | --- |
| 1 | 0 | `[ 0 ]` | The first test fails before the decrement. |
| 2 | 1 | `[ -1 ]` | The decrement happens first. The nonzero flag ends the loop. |
| 3 | 0 | `[ 5, 9 ]` | At exit the data stack holds 5 and the return stack holds 9. |

In `Body::loop_block` the checker saves the state at `BEGIN`. The path back must restore both stack shapes and any outstanding loans, with the same owners and references in the same positions. A fresh loan must end before leaving the iteration. The path out receives the state just after the flag is consumed.

In line 3 the body would discard both values, restoring the two empty stacks. Remove `R> drop` inside the body and the checker rejects the repeat even though the first test exits. A literal flag never exempts a path from checking. Run `cargo test --lib loop_header_and_exit_are_distinct_on_both_stacks`. Try `BEGIN 2 UNTIL` to confirm that any nonzero integer suffices.

</details>

## 20. How can a loop swap two owners?

```forth
: alternate ( i32 -- i32 )
    >R sample sample grayscale
    BEGIN R@ 0> WHILE
        swap R> 1- >R
    REPEAT R> drop & 0 0 red nip nip ;
0 alternate 1 alternate 2 alternate
```

Predict the red channel of the top image after each call. How would you implement `swap` if assigning one image to another variable moved it? What keeps a looping prompt responsive?

<details>
<summary>Compare the interpreter and generated Rust</summary>

The two images start in the order original, grayscale. One swap puts the original on top. A second restores the first order. The result is `[ 77, 255, 77 ]`. The counter stays on the return stack between iterations.

The [interpreter](../../src/runtime/mod.rs) takes all changed values into temporary storage, discards iteration locals and fills the next iteration's slots. A jump reuses the frame. The [Rust generator](../../src/backend/mod.rs) uses simultaneous assignment inside `loop` and returns exit values with `break`. In Rust, `(a, b) = (b, a)` reads both owners before writing either one. Sequential moves `a = b` and `b = a` lose the old `a` and leave `a` moved. See the [compiler experiment](../../arrive/evidence/ADV-RUNTIME-005.json) and [fixture](../../tests/fixtures/loops.kf).

In a fresh **REPL only**, enter `77`, then `BEGIN 0 UNTIL`, then `1+` as separate submissions. Even this small loop spends steps testing and jumping. Crossing 100,000 steps cancels the submission. The next line gives 78. Compiled programs have no interactive budget. Use a finite condition there. Run `cargo test --lib loop_iterations_reuse_slots_and_share_the_instruction_budget` and `cargo test --test repl loop_budget_error_rolls_back_pixels_and_new_words`.

</details>

Try the eight v0.4.3 [practice prompts](practice.jsonl) before reading the [checks](checks.md#phase-6d--v043).
