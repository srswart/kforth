# Lessons 63–66 · What can a worked example teach?

The [public lesson](../../tests/evaluation/primer.json) adds eleven worked examples to a short knotforth reference. The [experiment](../tech-direction/model-comparison.md) measures the effect on fresh problems. Use a clean v0.12.0 session for each example below. Write your prediction first.

## 63 · Follow one change at a time

```forth
42 9 2 swap -
```

The reference says that subtraction consumes the right operand first. A worked example adds the intermediate states. The three literals give `[42,9,2]`. After `swap` the stack is `[42,2,9]`. The final operation computes 2 minus 9, leaving `[42,-7]`.

**Exercise.** Remove `swap`. Now replace subtraction with multiplication and try both versions. Which edit could hide the other one?

<details><summary>Answer and evidence</summary>

Without the swap, subtraction gives `[42,7]`. Both multiplications give `[42,18]`. A commutative operation hides a reversal of these operands. The caller's 42 matters in every case. The public test `test_teaching_examples_are_executable` also changes the expected −7 to 7 and requires the scorer to reject it.

</details>

## 64 · Separate valid syntax from valid ownership

```forth
"hi" string & len nip
```

A literal becomes an owned String. The borrow leaves `[String,&String]`. The length read consumes the reference and leaves `[String,2]`. At that point `nip` may discard the owner. The final stack is `[2]`.

**Exercise.** Compare the following three inputs separately. Predict the first failing operation and the category for each one.

```forth
"hi" string dup
"hi" string & swap drop len
"hi" string & len nip 0 /
```

<details><summary>Answer and evidence</summary>

The first attempts to copy an owner with `dup`. The second tries to `drop` a borrowed owner before `len`. The last releases the owner correctly and then traps on division by zero. The three categories are `copy`, `loan` and `runtime`. The [scorer](../../tests/evaluation/score.py) classifies the first failure it observes. A correct diagnosis must distinguish those categories. In the comparison, diagnosis is a label task. It does not test whether a model can explain a repair.

</details>

## 65 · An output can be half right

```forth
: show ( i32 -- i32 ) dup emit ;
65 show
```

The definition copies 65, emits one copy as A and returns the other. The checker verifies the input and output types. Only execution can establish the emitted character.

**Exercise.** In a new session run `: show ( i32 -- i32 ) dup 1+ emit ;` and `65 show`. Then try `: show ( i32 -- i32 ) dup emit 1+ ;` in another session. Inspect the stack with `.s` after each call. Which test would pass if you only looked at the stack? Which would pass if you only looked at the output?

<details><summary>Answer and evidence</summary>

The first edit prints B and leaves 65. The second prints A and leaves 66. Both pass checking. A stack-only test misses the first error. An output-only test misses the second. [The public control test](../../tests/evaluation/test_compare.py) rejects even a single extra space in the lesson's expected text.

</details>

## 66 · A tie can conceal a change

Use the public controls T1 and D9. Run these lines separately.

```forth
8 2 3 swap dup * +
sample & >r drop r> width
```

Consider two **scripted** sets of predictions. The first says `[8,7]` and `copy`. The second says `[7]` and `loan`.

**Exercise.** Score both sets, then count gains and losses for the second. If we only knew the two totals, could we tell which skill improved?

<details><summary>Answer and evidence</summary>

The first program leaves `[8,7]`. The second rejects `drop` while a shared reference is on the return stack. Each set gets one of two correct. The second gains a diagnosis and loses a trace. The unchanged total conceals both. In `test_equal_totals_can_hide_two_changes` two additional blank responses count as failures in both sets. Run `python -m unittest discover -s tests/evaluation` after [setup](../../tests/evaluation/README.md).

</details>

Read the [actual comparison](../evaluations/phase-14a.md) and try the questions on [the scorer](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-009.md#check-for-understanding) and [the trial](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-010.md#check-for-understanding).
