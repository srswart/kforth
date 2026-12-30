# Lessons 9–12 · Numbers and flags in knotforth v0.4.1

[Earlier lessons](phase-6a.md) · [Word table](../tech-direction/prototype-contract.md#phase-6b-integers-and-flags) · [Practice](practice.jsonl)

Start each lesson with `reset`. Enter the lines in order at the terminal or in the playground console. The top of the printed stack is on the right. Predict each result before opening the explanation.

## 9. Where did the remainder go?

```forth
99 -17 5 /mod
-
depth
```

1. Which input is the divisor? Which result is on top?
2. Why is the remainder negative? Check that the quotient and remainder reconstruct −17.
3. If the two outputs traded places, would addition reveal the mistake? Would subtraction?
4. How many IDs does the checker allocate for `/mod`? How many values may a user definition return?

<details>
<summary>Follow the IDs</summary>

The first line leaves `[ 99, -2, -3 ]`. Division truncates toward zero and `5 × (−3) + (−2) = −17`. The next lines leave `[ 99, 1 ]` and `[ 99, 1, 2 ]`. Reversing the pair changes the difference to −1 while the sum stays −5.

The [checker](../../src/checker/mod.rs) keeps ID 0 for 99, consumes IDs 1 and 2, then assigns ID 3 to the remainder and ID 4 to the quotient. Both are integers. The Rust generator must bind both locals in stack order. A definition such as `: bad ( -- i32 ) -17 5 /mod ;` fails because a user word may return at most one value. Add `drop` for just the remainder or `nip` for the quotient.

Run `cargo test --lib division_produces_distinct_ids`. Study the [arithmetic questions](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-007.md#check-for-understanding).

</details>

## 10. Which operation rounds or wraps?

```forth
-7 2/ -7 2 /
clear
50000 50000 * 1000 /
50000 50000 1000 */
```

1. Why do the first two results differ by one?
2. Which intermediate result exceeds the positive `i32` range?
3. The checker knows the type of every operand. Why can it accept both products?
4. What happens to `-2147483648 abs`? Can widening just the intermediate product change that rule?

<details>
<summary>Trace the machine widths</summary>

The first line leaves `[ -4, -3 ]`. An arithmetic right shift preserves the sign and rounds down. Signed division truncates toward zero. `clear` empties the stack.

The exact product 2,500,000,000 exceeds 2,147,483,647. Ordinary `*` wraps to −1,794,967,296. Dividing by 1,000 then yields −1,794,967. With `*/` the [shared division helper](../../src/runtime/division.rs) multiplies in 64 bits, divides and only then narrows. The last stack is `[ -1794967, 2500000 ]`.

Checking enforces cell types and stack effects. Execution computes values. Each result is still a signed 32-bit cell, so the unrepresentable positive magnitude of the most negative integer wraps back to −2147483648. Run `cargo test --test repl signed_arithmetic_wraps`.

</details>

## 11. Can a comparison control a light?

```forth
: brightness ( i32 -- i32 ) 0 10 within 255 and ;
125 60 /mod swap dup brightness
9 brightness 10 brightness
```

1. What do the first three numbers in the result represent?
2. Why does `within` accept 9 and reject 10? Would it accept −1?
3. Why would converting true to 1 give a dim light? What would `42 and` do to that 1?
4. Predict `-1 1 <` and `-1 1 u<`. Which bit changed in the left operand?

<details>
<summary>Trace the timer</summary>

| Operation | Stack |
| --- | --- |
| `125 60 /mod` | `5 2` |
| `swap dup` | `2 5 5` |
| `0 10 within` inside the call | `2 5 -1` |
| `255 and` | `2 5 255` |
| `9 brightness 10 brightness` | `2 5 255 255 0` |

The light is at full brightness five seconds into minute two. `within` includes the lower bound and excludes the upper one. It compares unsigned distances from the lower bound. For −1 the distance from 0 is 4,294,967,295. Forth true is −1, with every bit set. AND keeps all of 255. A 1 would keep only the lowest bit of 255 and lose all of 42. Signed `<` returns −1 here and unsigned `u<` returns 0. The same bits have different interpretations.

Run **Examples → Numbers and flags**. The [compiled example](../../examples/numbers.kf) packs the three values as `2 × 100000 + 5 × 1000 + 255 = 205255`. Compare the [playground questions](../../arrive/systems/081-freecast-core/advances/ADV-WEB-006.md#check-for-understanding).

</details>

## 12. Which errors happen before execution?

```forth
sample
& invert
&mut invert 12 0 /
& 0 0 red nip
invert
```

1. Which line fails type checking? What kind of reference would authorize the edit?
2. Which line passes checking and then fails at runtime? Is the edit visible?
3. Which effect of `invert` does the last line use? Does the runtime need to guess?
4. Replace the division with `1 32 lshift`. Does the pixel change? How would a compiled browser caller observe this failure?

<details>
<summary>Trace the session boundary</summary>

The first line commits an image. The second gives `invert` only a shared reference. The checker rejects that call. The third line supplies an exclusive reference, so the interpreter edits a tentative image before the zero divisor fails. The next read still returns `[ 255 ]`. The last call flips every bit of the integer, giving `[ -256 ]`.

The checker resolves the operation from the top type. Run `see invert` to inspect both effects. A shift by 32 also fails at runtime and preserves the prior picture. When a host calls a compiled Wasm export, a failed operation traps. The interactive browser uses a separate Wasm interpreter that reports an error and keeps the last committed state.

Run `cargo test --test repl integer_faults_discard` and `cargo test --test terminal the_console_keeps_a_mask`. Read the [flags questions](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-003.md#check-for-understanding).

</details>

Try the [eight v0.4.1 prompts](practice.jsonl) before opening the [answer key](checks.md#phase-6b--v041). The public exercises are for study. Save unseen combinations for an independent model trial.
