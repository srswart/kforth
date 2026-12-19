# Lessons 59–62 · Measuring kforth understanding

The following are public examples. Try them in a fresh kforth v0.12.0 session. The private tasks are reserved for the model trial.

## 59 · A passing checker and a wrong word

```forth
: gap ( i32 i32 -- i32 )
    dup * swap dup * - ;
77 3 5 gap
```

We want the square of the first input minus the square of the second. Predict the whole stack. The first square computed is 25. After `swap`, 3 is on top. Squaring leaves `[77,25,9]`. Both operands have the expected integer type, so the checker accepts the subtraction.

**Exercise.** What goes wrong if the only probe is `4 4 gap`? Fix the word without adding a local variable.

<details><summary>Answer and evidence</summary>

Both implementations give zero for equal inputs. The original returns `[77,16]` for the example above. Add `swap` immediately before `-` to get `[77,-16]`. The public control named `reversed` fails at probe 2. See [the scorer](../../tests/evaluation/README.md).

</details>

## 60 · A failed edit leaves evidence

Enter each line separately.

```forth
4 variable n 77
99 n ! 65 emit 1 0 /
n @
```

The second line has compatible types. The runtime stages a write and the letter A before division fails. Look at the console output and remaining stack independently.

**Exercise.** Predict the bytes emitted and the result of `n @`. Repeat from a reset with `1 1 / drop` in place of `1 0 /`.

<details><summary>Answer and evidence</summary>

The failing submission emits zero bytes and leaves `[77]`. The read gives `[77,4]`. In the successful variant the single byte is 65 and the read gives `[77,99]`. Run `python tests/evaluation/score.py` after [setup](../../tests/evaluation/README.md). The rollback check uses the same session for all three lines. Starting a new one between lines would lose the evidence.

</details>
