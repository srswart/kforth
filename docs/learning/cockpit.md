# Review a bowling word in the terminal

Open a disposable copy of the one-rack [project](cockpit-bowling/main.kf) from the checkout. The cockpit uses the caller and pinned packages named by the project. Normal project checks still require a solution for every goal. The cockpit can run a separately checked dictionary of independent definitions while a goal is pending.

```sh
work=$(mktemp -d)
cp -R docs/learning/cockpit-bowling "$work/game"
kforth cockpit --project "$work/game"
```

## Predict, run, inspect

1. Type `/roll` and press Enter. Inspect `roll ( i32 -- i32 )`. Press `c` to follow a direct call, or `b` for callers. Backspace returns to the list. Clear the search with `/`, Ctrl-U and Enter. Tab cycles project words, pending goals and the full vocabulary. Module-qualified names distinguish words that share a spelling.
2. Search for `roll` again. Press `p`, paste the replacement below and press Enter. It accepts any individual roll from zero through ten. Predict what happens after a seven, including the value of the variable `down`.
3. Press `e`, enter `4 after-seven down @ => [ -2, 7 ]` and press Enter. Press `]` to step forward or `[` to step back. Each stop precedes the displayed instruction. The top of each stack is at the right. The last result includes the input expression’s final stack. PgDn scrolls long bodies and diagnostics.
4. Press `e`, Ctrl-U, then try `3 after-seven down @ => [ 0, 10 ]`. Repeat the four-pin case. Each run starts with an empty stack and the initial project storage. The proposal is attached to the word until you discard or save it.
5. Press `d` to discard. Preview a corrected body using `standing` in place of `10`. Try it with `a`; the header shows the active session revision. To verify persistence with a visible edit, prefix the corrected body with `0 +`, then use `s` and Enter. Reopen with `r`. To leave the source untouched, discard instead.
6. Clear the search and use Tab to inspect the pending goal. Press `g` to inspect the public goal fields. With a configured trusted profile, entering its name and pressing Enter sends the request. The result is a proposal. You can browse while waiting and discard with `d`. Saving a generated goal publishes its checked solution lock. The walkthrough and automated checks run without a provider.

**Replacement body for step 2**

```forth
dup 0< over 10 > or if drop -2 else down @ + down ! 0 then
```

The checker verifies the input and result types on each branch. A return of −2 completes normally. An assertion must observe the stored pin count to tell whether a rejected roll changed the game. The proposed body can run in an isolated example even when a project assertion fails. Activation and saving require a checked revision and passing executable project tests. The test count and any excluded pending goals appear in the evidence. Each save rechecks the source revision, package pins and solution lock before publication.

## Write a request as text

```forth
use: Bytes
: request ( -- Buffer ) r#"{"rolls":[7,4]}"# string from-text ;
```

The literal pushes immutable text. `string` creates an owner. Inside `from-text`, `&` leaves that owner below a read loan. `utf8-bytes` ends the loan and returns a new buffer. `nip` discards the String, leaving the independent Buffer. The compiler knows the types and tracks the loan. The byte count and value at a given offset are runtime facts. Both string spellings are single-line. Backslashes are literal in both. The raw form terminates at the first double quote immediately followed by a hash.

The cursor carries its owned Buffer and a byte offset together. From `"é" string from-text 0 Cursor`, successive `read-next` calls return bytes 195, 169 and −1. Unpack each `ReadResult` with `ReadResult.*` to recover the next cursor under the byte. At end of input the offset remains 2. A negative offset is outside the cursor’s valid domain. This prototype keeps the one-result word signature and uses ordinary records.

For a returned Buffer, try `request => utf8 {"rolls":[7,3]}` in an example on a project containing the word. The cockpit compares every byte. A failure shows the first differing offset, expected and actual octets and a bounded preview. Non-UTF-8 results have a binary preview. The portable test equivalent consumes two buffers with `Bytes::first-difference`.

**Exercise.** Predict the mismatch offset above and the value of the actual byte. Predict both second-roll outcomes before running them. Explain why formatting −2147483648 by taking its positive absolute value fails. Then run the [fixture](../../examples/ranges.kf) and compare with the [answers and execution evidence](cockpit-answers.md).
