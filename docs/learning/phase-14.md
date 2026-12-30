# Lessons 59–62 · Measuring knotforth understanding

The following are public examples. Try them in a fresh knotforth v0.12.0 session. The private tasks are reserved for the model trial.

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

## 61 · Diagnose the first invalid step

```forth
sample & >r drop r> width
```

The image is an owner. `&` adds a shared reference. After `>r` the data stack shows only the owner, but the return stack holds its reference. In a traditional Forth the programmer must track what remains live. knotforth checks the loan across both stacks.

**Exercise.** Predict the first rejected word and category. Replace `drop` with `dup`, then test `sample dup` in isolation. Finally try `sample & >r r> width nip`. Which change actually fixes the program?

<details><summary>Answer and evidence</summary>

The first `drop` tries to destroy a borrowed owner. That is a loan conflict. With `dup`, knotforth reports “cannot duplicate a borrowed Image”. The saved reference is still live, so this also scores as a loan conflict. In `sample dup` the loan is absent. The checker now rejects a copy of an owner. Restoring the reference lets `width` consume it. The stack becomes `[Image,256]`. Now `nip` can remove the owner and leave 256. Compare public exercise D9 with the diagnostic controls in [controls.json](../../tests/evaluation/controls.json).

</details>

## 62 · What did the feedback tell you?

```forth
: bytes ( String -- i32 ) & len ;
```

The checker sees `[String,&String]` just before `len` and `[String,i32]` after it. The contract requires one integer. Compare three possible answers to the public R1 exercise.

```forth
: bytes ( String -- i32 ) & len ;
: bytes ( String -- i32 ) drop 0 ;
: bytes ( String -- i32 ) & len nip ;
```

**Exercise.** Test each answer in a separate fresh session. After a successful definition try `"" string bytes`, then `clear` and `11 "λx" string bytes`. How many answers pass checking? How many solve the task? Could compiler acceptance identify the better of the last two answers?

<details><summary>Answer and evidence</summary>

Two of three pass checking. They both return zero for the empty string. Only the last one preserves 11 and returns 3 for the second probe. Lambda occupies two UTF-8 bytes and x occupies one. With `nip`, the shared loan has ended by the time the owner is removed. If a model sees the second probe's expected result while revising, you can no longer claim that it solved the task with checker feedback alone.

The [paired replay test](../../tests/evaluation/test_score.py) exercises a wrong accepted answer and a successful revision. Compare that scripted control with the [measured results](../evaluations/phase-14.md). The model never receives the private probes.

</details>
