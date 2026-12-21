# Goal words and offline synthesis

Start with [goal.kf](../../examples/goal.kf) in a new scratch directory. Use a fresh copy for each exercise. Run `kforth solve goal.kf --offline` before exercises that need a saved lock. Run Cargo and Python checks from the repository root. [Setup](../development.md#solve-a-goal-offline) · [Verification](../evaluations/phase-20c.md)

## 122 · Where is the body?

[ADV-SYNTAX-010](../../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-010.md)

In a traditional colon definition, the words before `;` are instructions. A goal has a signature and evidence instead. In `goal: twice ( i32 -- i32 ) using: dup + T{ 3 twice -> 6 }T ;` the parser saves two permitted names and one assertion. It emits no call to `dup`.

Enter that line in `kforth repl` in two parts, breaking before `T{`. What happens before and after the semicolon? Try `7 twice` and then `solve twice` followed by `7 twice`.

<details>
<summary>Check your prediction</summary>

The prompt waits for completion, then lists an open goal. Calling it fails with `unknown word`. Search tries the empty body first, which gives 3. The second attempt, `dup +`, gives 6. Now 7 becomes 14. A proposed `dup + ; : bad ( -- ) ;` fails the separate body parser. See `src/syntax/goals.rs` and `cargo test --lib goal_options`.

</details>

## 123 · Can a helper hide a side effect?

[ADV-CHECKER-020](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-020.md)

A stack effect describes values. It cannot tell you whether a word prints. With `: hidden ( i32 -- i32 ) dup . ;`, input 3 becomes `[3, 3]`, printing consumes one copy and leaves 3. A caller would observe a perfect identity if it looked only at the stack.

Save that definition before `goal: g ( i32 -- i32 ) using: hidden T{ 3 g -> 3 }T ;` in a clean file. Run `kforth solve goal.kf --offline`. Try replacing `dup .` with `dup drop`. What if the helper moves below the goal?

<details>
<summary>Check your prediction</summary>

The checker follows reachable instructions and rejects the printing helper. The pure version qualifies, although the empty body also solves this identity. A later helper misses the frozen declaration scope. In `src/checker/goals.rs` follow `allowed` and `vocabulary`. Run `cargo test --lib goal_scope`.

</details>

## 124 · Which lock is this?

[ADV-PACKAGES-004](../../arrive/systems/081-freecast-core/advances/ADV-PACKAGES-004.md)

Imagine a reader accepting any newline-terminated UTF-8 file. A dependency list and a set of verified bodies would both pass. The shared reader checks the expected header before a format-specific decoder interprets any row.

Solve the sample. In your scratch copy, change only the first line of `kforth.solve.lock` to `wrong` and run `kforth check goal.kf`. Does checking repair the file? Run `cargo test --lib separate_headers` for an interrupted write too.

<details>
<summary>Check your prediction</summary>

A malformed header prevents use. The bytes remain as edited. Restore the saved copy to check again. The test in `src/packages/lockfile.rs` also stops a staged write before publication and finds the previous bytes intact.

</details>

## 125 · What makes two goals the same?

[ADV-SYNTH-001](../../arrive/systems/081-freecast-core/advances/ADV-SYNTH-001.md)

The sample lock holds separate digests for the specification, eligible vocabulary and body. With `>r max r> min` unchanged, changing `-> 5` to `-> 6` changes the example and therefore the specification. A timestamp records a particular search.

Solve the original twice. Compare the two JSON rows and ignore the clock. Now edit the example and run `kforth check goal.kf`. Would a matching body digest be enough?

<details>
<summary>Check your prediction</summary>

Both searches give the same three digests. Editing the example reopens the goal even if the old body digest is intact. Conversely, editing only the body without updating its digest fails decoding. Inspect `identity` in `src/synth/lock.rs` and run `cargo test --lib lock_identity`.

</details>

## 126 · A short answer can be wrong

[ADV-SYNTH-002](../../arrive/systems/081-freecast-core/advances/ADV-SYNTH-002.md)

The proposed body `max min` has the right height. On `5 0 10` it computes `min(5, max(0, 10))` and returns 5. On `-3 0 10` it returns −3. In this split the latter example is withheld, and the law also exercises the guarantee.

Put `max min` alone in `bodies.txt`. Run `kforth solve goal.kf --offline --replay bodies.txt`. Does it get as far as comparing the compiled result? Replace the line with `>r max r> min` and retry.

<details>
<summary>Check your prediction</summary>

The first proposal reaches a failing postcondition during a law draw. It stops at Contracts. The second passes through Agreement. Matching wrong answers on two engines would still fail an assertion. In `src/synth/gate.rs` see `with_direct`. Run `cargo test --lib seven_stages`.

</details>

## 127 · What can the next attempt learn?

[ADV-SYNTH-003](../../arrive/systems/081-freecast-core/advances/ADV-SYNTH-003.md)

Consider a goal accepting a `String` and the proposal `& swap drop`. The loan begins at byte 0. After swapping, `drop` at byte 7 would destroy the owner. Those positions belong to the proposed body, so the next attempt can use them.

Change only the second expected value in the sample from 0 to 9. Replay `>r max r> min`. Compare the failure with `cargo test --lib replay_can_locate`. Which details should a repair request carry?

<details>
<summary>Check your prediction</summary>

The hidden mismatch reports Withheld. It omits the changed value, example location and stack. The public borrow error can identify both byte positions. `cargo test --lib replay_redacts` inspects all eight requests, including the feedback after a failed attempt. See `src/synth/propose.rs`.

</details>

## 128 · Two stacks in a breadth-first search

[ADV-SYNTH-004](../../arrive/systems/081-freecast-core/advances/ADV-SYNTH-004.md)

Trace `-3 0 10`. After `>r` the data stack is `[-3, 0]` and the return stack is `[10]`. After `max` they are `[0]` and `[10]`. Then `r>` gives `[0, 10]` and `[]`. Finally `min` leaves 0.

Can the prefix `>r max` be a complete solution? Solve the sample and count proposals. Run `cargo test --lib overloads_and_return_states` to compare a tiny vocabulary with exhaustive enumeration.

<details>
<summary>Check your prediction</summary>

The data height looks right, but 10 is still saved. The prefix may grow. It cannot return yet. In the sample the sixth candidate passes. `src/synth/enumerate.rs` prunes impossible heights and gives complete candidates to the ordinary checker. Two prefixes with the same heights can contain different values.

</details>

## 129 · When a helper changes

[ADV-CORE-015](../../arrive/systems/081-freecast-core/advances/ADV-CORE-015.md)

Save `: twice ( i32 -- i32 ) dup + ; goal: g ( i32 -- i32 ) using: twice T{ 7 g -> 14 }T ;`. Search records `twice`. Replacing its implementation with `1+` changes 14 to 8 and preserves its effect.

Solve in a fresh directory. Make the edit and run `kforth check goal.kf`. Does the lock need to change for the checker to catch the mistake?

<details>
<summary>Check your prediction</summary>

No. Verification reruns the body against the current helper. The goal reopens and the lock stays untouched. Restore the original helper and check again. Follow `Solutions::verify` in `src/synth/mod.rs` and run `cargo test --lib verify_locks_even`.

</details>

## 130 · Publishing one answer

[ADV-CORE-016](../../arrive/systems/081-freecast-core/advances/ADV-CORE-016.md)

Use two goals in a fresh file. Start with lesson 122 and append `goal: inc ( i32 -- i32 ) using: 1+ T{ 2 inc -> 3 }T ;`. Searching with `--goal twice` can commit a useful row while `inc` remains open.

Run `kforth solve goal.kf --goal twice --offline`, then `kforth check goal.kf`. Solve `inc` the same way and check again. What if another writer changes the lock while the first is staging its answer?

<details>
<summary>Check your prediction</summary>

The first check reports `inc`. The second succeeds with both rows. A changed revision aborts the staged update. Run `cargo test --lib interrupted_or_racing` and `cargo test --test projects solve_only`. Follow `publish` in `src/synth/mod.rs`.

</details>

## 131 · What survives a failed search?

[ADV-REPL-006](../../arrive/systems/081-freecast-core/advances/ADV-REPL-006.md)

In a fresh terminal enter `: inc ( i32 -- i32 ) 1+ ; 6 ' inc`. The stack holds 6 and a token. Declare `goal: h ( i32 -- i32 ) using: dup T{ 1 h -> 4 }T ;`. The empty body gives 1 and every nonempty sequence grows the stack.

Enter `solve h`, `.s` and `execute`. Predict the stack. Then define `: goals ( -- i32 ) 2 ;` and enter `goals`.

<details>
<summary>Check your prediction</summary>

Search exhausts and leaves the token usable. Execution gives `[ 7 ]`, then the user word gives `[ 7, 2 ]`. Existing words take priority over bare prompt commands. See `src/repl/mod.rs` and run `cargo test --test repl pending_goals`.

</details>

## 132 · Which browser result is current?

[ADV-WEB-021](../../arrive/systems/081-freecast-core/advances/ADV-WEB-021.md)

Open the offline playground, select **Examples → Goal words**, tap **Solve**, then **Export lock**. The editor still contains the specification. **Run** executes the verified definition and shows 10. **Test** reports three assertions and one law.

Edit the first expected result to 6 and use **Import lock** with the saved file. Can the old worker change the running program? Restore the example and import again.

<details>
<summary>Check your prediction</summary>

The stale import fails and leaves the prior console intact. The original source accepts the lock after verification. **Stop** also invalidates a pending reply. In `web/compiler.js` find `invalidateSolution`. `python3 tests/browser.py` exercises import, cancellation and delayed delivery.

</details>

## 133 · What can an editor promise?

[ADV-TOOLING-007](../../arrive/systems/081-freecast-core/advances/ADV-TOOLING-007.md)

A call to `limit` has a declaration in the source and a saved proposal in a sibling document. Opening a matching lock gives the language server both locations. Hover can show the proposer without evaluating any examples.

Run `cargo test --test lsp solution_document`. Predict the definition locations after changing only the expectation, then after restoring it and corrupting only the lock.

<details>
<summary>Check your prediction</summary>

Both edits remove the stale body location. The declaration remains. Restore both documents to get the second location back. In `src/tooling/mod.rs` follow `static_input`. An explicit test action checks execution. Hover cannot certify the behavior of a changed helper.

</details>

## 134 · Could the test accept a fabricated success?

[ADV-HOSTS-016](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-016.md)

A fake row containing `drop drop` and the expected pass counts would leave the original value. The out-of-range checks immediately distinguish 99 from 10. A detector that reads only counts could miss the substitution.

Run `python3 tests/hosts.py` with the host tools installed. Look for the rejection of a fabricated solution before the two independent searches. Why do the final runs count seven checks when `kforth test goal.kf` reports four?

<details>
<summary>Check your prediction</summary>

The host suite first checks the expected body and evidence. It adds three independent calls to `clamp` with expected outputs 5, 0 and 10 after search. The three original assertions and one law make seven. Inspect `check_goals` in `tests/hosts.py`. This finite evidence leaves room for other wrong bodies.

</details>
