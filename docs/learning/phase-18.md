# Phase 18 · Standard library

## 88 · Can a stack mistake give the right answer?

Start `kforth repl --stdlib numeric`. In the offline playground, choose **Examples → Numeric helpers**, press **Run**, then enter `clear` in the console. Predict the stack after each line. The rightmost value is on top.

```forth
use: Numeric
99 11 10 0 clamp
10 0 10 in-range?
```

<details>
<summary>Trace the data and return stacks</summary>

`use: Numeric` adds no values. The host has already supplied [the source](../../stdlib/numeric.kf). The checker resolves public names in this scope and checks that either path through `IF` leaves the same stack types. At runtime, `>` compares the bounds as signed integers. Here 10 is greater than 0.

| After | Data stack | Return stack |
| --- | --- | --- |
| Push arguments | `99 11 10 0` | empty |
| `2dup >` | `99 11 10 0 -1` | empty |
| `IF swap THEN` | `99 11 0 10` | empty |
| `>r` in the private helper | `99 11 0` | `10` |
| `max` | `99 11` | `10` |
| `r> min` | `99 10` | empty |

The next line asks whether 10 is inside the closed interval. `rot dup >r -rot` turns `x a b` back into `x a b` with one copy of `x` saved on the return stack. While `clamp` runs, its saved upper bound sits above that copy. `r> =` compares the clamped value with the original. The final stack is `[ 99, 10, -1 ]`. The familiar Forth `within` uses an unsigned interval with an excluded upper bound. It answers a different question.

The checker can distinguish an i32 from a borrowed string. All three arguments here are i32s, so it needs our help to catch an argument in the wrong position.

</details>

### Exercise

Write two words. `percent` clamps a signed input to 0 through 100. `valid?` returns the kforth flag for an input already in that range. Each has effect `( i32 -- i32 )`. Try −2, 0, 50, 100 and 101. Now insert `rot` just before each library call. Which tests still pass?

<details>
<summary>Run the solution and test the mistake</summary>

Use a fresh terminal with the same option. In the playground, keep the Numeric attachment, replace the root with these definitions and press **Run**.

```forth
use: Numeric
export : percent ( i32 -- i32 ) 0 100 clamp ;
export : valid? ( i32 -- i32 ) 0 100 in-range? ;
: main ( -- i32 ) 101 percent ;
```

In the terminal enter `clear` followed by `-2 valid? 0 valid? 50 valid? 100 valid? 101 valid?`. In the playground, **Compile** and call each export with one signed argument.

| Input | `percent` with or without `rot` | `valid?` | `valid?` with `rot` |
| ---: | ---: | ---: | ---: |
| −2 | 0 | 0 | −1 |
| 0 | 0 | −1 | −1 |
| 50 | 50 | −1 | 0 |
| 100 | 100 | −1 | 0 |
| 101 | 100 | 0 | 0 |

`50 0 100 rot` leaves `0 100 50`. Clamping 0 between 50 and 100 still gives 50. In fact, sorting the two bounds makes `clamp` return the middle of the three numbers in every permutation. No result-only test of `percent` can distinguish the rotation. Membership singles out the first argument. Asking whether **0** lies between 50 and 100 exposes the mistake.

For independent evidence run `cargo test --locked --test libraries numeric_`. The tests compare both words with Rust across 225 triples and check that a caller's 99 survives. Try the [browser and CLI example](../../examples/clamp.kf) with [the same library](../tech-direction/standard-library.md).

</details>
