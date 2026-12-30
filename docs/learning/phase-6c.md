# Lessons 13–16 · Decisions and ownership in knotforth v0.4.2

Use a fresh [terminal or playground](../development.md#try-a-conditional) for each lesson. Predict the stack from left to right, with the top on the right. The playground inspector displays the top first. See the [conditional rules](../tech-direction/prototype-contract.md#phase-6c-conditionals) and [five advances](../roadmap.md#phase-6c).

## 13. Which tokens close the block?

Enter these three lines separately.

```forth
2 IF
  0 IF "skip" ELSE "THEN" THEN
ELSE "other" THEN
```

1. When does the console display a result?
2. Which `THEN` is a string, and which one closes the inner `IF`?
3. Replace the last line with `ELSE "other" ELSE`. Would another line fix it?

<details>
<summary>Trace the parser and the stack</summary>

The [parser](../../src/syntax/mod.rs) collects a block for each `IF`. The scanner consumes an entire quoted string or comment before the parser considers control words. The first two lines reach the end of the submission with the outer block still open. [Session::feed](../../src/repl/mod.rs) keeps that input. A second `ELSE` for the same block fails immediately at that token.

| Step | Stack | Reason |
| --- | --- | --- |
| `2 IF` | `[ ]` | Any nonzero integer selects the first arm. The flag is consumed. |
| `0 IF` | `[ ]` | Zero selects the inner false arm. |
| `"THEN"` | `[ "THEN" ]` | This is static text. |
| The two closing markers | `[ "THEN" ]` | Both decisions are complete. The outer false arm is skipped. |

Change 2 to 0 to get `[ "other" ]`. For a parser test that also places markers inside comments, run `cargo test --locked conditional_grammar`.

</details>

## 14. Can a skipped division fail?

```forth
: share ( i32 -- i32 )
    dup 0= IF drop 0 ELSE 100 swap / THEN ;
0 share 4 share -5 share
```

1. What is the stack after `dup 0=` for a divisor of 4?
2. Why does the true arm start with `drop`?
3. What changes if the test becomes `0<>`? Try the two definitions in separate sessions.

<details>
<summary>Trace one call for each divisor</summary>

| Step | Input 0 | Input 4 | Input −5 |
| --- | --- | --- | --- |
| `dup 0=` | `0 −1` | `4 0` | `−5 0` |
| `IF` | `0` | `4` | `−5` |
| Chosen code | `drop 0` | `100 swap /` | `100 swap /` |
| After `THEN` | `0` | `25` | `−20` |

The three calls leave `[ 0, 25, -20 ]`. The [file example](../../examples/guard.kf) adds those answers and returns 5. Omitting `drop` would leave two cells on the true path and one on the false path. The [checker](../../src/checker/mod.rs) rejects that difference at `THEN`.

Inverting the test keeps the types valid. It makes zero reach the division and sends 4 to the fallback. A runtime failure restores the stack from before the submission. Run `cargo test --locked guard_example`. Unlike a mask applied after arithmetic, a guard skips the operation itself.

</details>

## 15. What can cross a join?

```forth
sample 0 IF dup drop THEN
sample 1 IF & ELSE & THEN width nip
sample 1 IF grayscale THEN & 0 0 red nip
```

1. The first line has a false flag. Why check the copy anyway?
2. The second line leaves an image and a shared reference in both arms. What information is missing from that description?
3. Try the third line with flags 1 and 0. Do the two paths have to return the same owner ID?

<details>
<summary>Track owners and outstanding loans</summary>

The first two submissions fail before creating an image. A skipped arm must still be valid knotforth. `dup` cannot copy an image. For the second case, label the initial image A. The two checker states end as `[ A, &A₁ ]` and `[ A, &A₂ ]`. Each reference came from a separate borrow site. [Loans::check_join](../../src/checker/loans.rs) refuses to merge them. A reference created before `IF` can stay live if both it and its owner keep the same IDs and positions on both paths.

A repair is `sample 1 IF ELSE THEN & width nip`, which leaves 256. Both arms are empty, so the whole conditional can also be removed. Another repair is `sample 1 IF & width ELSE & height THEN nip`. Both loans end before the join.

In the last example the first path consumes A and returns an image B. The implicit false path leaves A. Both are unborrowed images, so the selected one moves into a common result slot. Borrowing that result is safe. The red byte is 77 after grayscale or 255 after the skipped edit. See `cargo test --locked branches_track` and the [decision about pairing loans](../../arrive/evidence/ADV-CHECKER-008.json).

</details>

## 16. How does the next word find its input?

```forth
9 1 IF 2 ELSE 3 THEN +
```

1. Predict the result. Repeat with flag 0. Does the input ID used by `+` change?
2. Replace 2 with `1 0 /`. Which flag now succeeds?
3. Define `: probe ( -- i32 ) depth ;` and `: ask ( i32 -- i32 ) IF probe ELSE 0 THEN ;`. Compare `1 ask` and `99 1 ask` with `clear` between probes.

<details>
<summary>Follow the same IDs into both engines</summary>

| Position in the checked program | Value IDs | What happens |
| --- | --- | --- |
| Before `IF` | 0, 1 | 9 and the flag have separate slots. |
| Start of either arm | 0 | The checker has consumed the flag. |
| True exit | 0, 2 | The true literal has ID 2. |
| False exit | 0, 3 | The false literal has ID 3. |
| Join | 0, 4 | Only the differing position needs a fresh ID. |
| After `+` | 5 | Add IDs 0 and 4 to obtain 11 or 12. |

[Body::conditional](../../src/checker/mod.rs) checks both arms with a shared ID counter. The [interpreter](../../src/runtime/mod.rs) jumps over unselected instructions. The chosen exit transfers its value to slot 4, leaving gaps for unused IDs. The [Rust generator](../../src/backend/mod.rs) uses an `if` expression whose arms return tuples. Both produce the same values without duplicating an owner. With the failing division, only flag 0 succeeds and leaves 12.

The two `ask` probes leave `[ 0 ]` and `[ 99, 1 ]`. The caller's 99 contributes to depth even though `ask` cannot consume it. In the [compiled fixture](../../tests/fixtures/branch.kf), `1 nested-depth` returns 51 in isolation. Inside `main` it sees the running total underneath and contributes 52. This explains the [extra unit in 937](../../arrive/evidence/ADV-BACKEND-003.json). Run `cargo test --locked branches_keep` and `cargo test --locked conditional_slots`, then inspect the generated Rust for the fixture.

</details>

Try the eight v0.4.2 [practice prompts](practice.jsonl) before reading the [answers](checks.md#phase-6c--v042).
