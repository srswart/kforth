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

Write two words. `percent` clamps a signed input to 0 through 100. `valid?` returns the knotforth flag for an input already in that range. Each has effect `( i32 -- i32 )`. Try −2, 0, 50, 100 and 101. Now insert `rot` just before each library call. Which tests still pass?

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

## 89 · When is one byte too few?

Start `kforth repl --stdlib text --stdlib bytes`. In the offline playground choose **Examples → Text and bytes**, press **Run** and enter `clear` in the console. Enter these lines one at a time. Predict the stack after the failed line before asking for `.s`.

```forth
use: Text use: Bytes
"é!" string & len
drop 1 prefix
.s
drop 2 prefix PrefixResult.*
```

<details>
<summary>Trace the failure and the retry</summary>

The UTF-8 bytes of `"é!"` are `C3 A9 21` in hexadecimal. A one-byte prefix ends between `C3` and `A9`. A two-byte prefix contains `é`. Three bytes include the exclamation mark.

| Step | Stack, top at right |
| --- | --- |
| `"é!" string & len` | `String("é!") 3` |
| `drop 1` in the next submission | `String("é!") 1` |
| `prefix` fails, then `.s` | `String("é!") 3` |
| `drop 2 prefix` | One `PrefixResult` holding two owners |
| `PrefixResult.*` | `String("é!") String("é")` |

The failed submission undoes its `drop` too. Omitting that word on the retry leaves 3 where `prefix` expects the string. Inside [Text](../../stdlib/text.kf), `>r & r>` saves the count, borrows the owner and retrieves the count. `utf8-prefix` ends that loan and copies the requested bytes. The record moves the original and the new owner together. Try `&mut "?" push` to edit just the copy.

The checker can prove which owner is borrowed. An offset from a caller can vary at runtime. Rust checks the requested slice. Direct Wasm first checks the length and then looks for a continuation byte at an interior cut. Valid UTF-8 can still split a displayed character such as a letter followed by a combining accent.

</details>

### Exercise

A traditional Forth `MOVE` works with addresses. Here [Bytes](../../stdlib/bytes.kf) takes two distinct buffer owners, two offsets and a count. Enter the following lines. Predict which byte ends up at destination index zero, then change the count from 2 to 3. How can you recover both owners?

```forth
clear
3 buffer &mut 0 195 b! &mut 1 169 b! &mut 2 33 b!
2 buffer &mut 0 7 b!
1 0 2 copy-range CopyResult.*
& 0 b@
```

<details>
<summary>Check the bytes and recover both buffers</summary>

The source contains `[195, 169, 33]`. The destination starts at `[7, 0]`. The source offset is 1, the destination offset is 0 and the count is 2. Both ranges end exactly at their lengths. The answer is 169, even though a text prefix cannot end between the first two bytes. The last line leaves both owners and 169.

To test failure, repeat from `clear` and enter `1 0 3 copy-range CopyResult.*` on the fourth line. Both original buffers are still on the stack. `& 0 b@` now returns 7. Enter `drop 1 0 2 copy-range CopyResult.*` to retry. `& 1 b@` returns 33. Enter `drop swap & 0 b@` to verify the source still begins with 195.

The checker refuses a copy if a conflicting loan is still live, even on the return stack. At runtime both offsets and counts must fit before a write. Selecting `CopyResult.destination` discards the source. Unpacking with `CopyResult.*` keeps both.

Run `cargo test --locked --test ranges` for the boundary and budget tests. In the playground, **Compile** the [example](../../examples/ranges.kf) and call `prefix-size(1)`, `prefix-size(2)` and `octet(1)`. Expect a failed call, 2 and 169. See [the range contract](../tech-direction/storage.md#checked-ranges) for work limits.

</details>

## 90 · Who owns the last label?

**Predict.** You push 3 and then 7. Can one word remove 7, return it and still leave a usable collection if words have at most one result? Track 99 to catch an accidental extra drop.

Start `kforth repl --stdlib sequences` and enter one line at a time. In the playground, select **Examples → Typed sequences** and press **Run** for the example, or use a fresh project with **Libraries → Add Sequences** and run `use: Sequences` in the editor before trying the remaining lines at the prompt.

```forth
use: Sequences
99 3 7 int-pair
&mut Ints.pop
swap & len nip
```

<details>
<summary>Trace the owner, loan and result</summary>

The rightmost item is on top. Braces show the live contents here. The terminal shows length and capacity instead, such as `Sequences::Ints(1/2)`.

| After | Stack | Change |
| --- | --- | --- |
| `int-pair` | `99 {3,7}` | One owner holds both values. |
| `&mut` | `99 {3,7} loan` | The owner stays in place. |
| `Ints.pop` | `99 {3} 7` | The loan ends and the last item moves out. |
| `swap & len` | `99 7 {3} 1` | A shared loan reads the new length and ends. |
| `nip` | `99 7 1` | The sequence and the remaining 3 are discarded. |

The Rust analogy is calling `pop` through `&mut Vec<T>`. Rust returns `Option<T>`. Here an empty pop fails the submission. In a Forth that stores cells by address you might retain a pointer into the old last slot. In knotforth a later push can reuse that space, so the checker lets you take a value out or copy an eligible one. It never hands out that address.

</details>

**Try it.** In the same terminal enter these lines separately. Predict which one fails and what `.s` prints. Repair just the failing line to leave the UTF-8 byte count.

```forth
clear
record: Label ( s String ) ;
sequence: Labels Label ;
1 Labels &mut "é🙂" string Label Labels.push
& 0 Labels.at nip Label.s & len nip
.s
```

<details>
<summary>Repair, implementation and evidence</summary>

The [checker](../../src/checker/records.rs) sees a `String` inside `Label` and rejects `Labels.at` before the program runs. Index zero is in bounds, but a shared read cannot produce another owner. `.s` still prints `[ Labels(1/1) ]`.

Enter `&mut Labels.pop nip Label.s & len nip`. The first `nip` drops the empty sequence, the second drops the text after reading it. The two characters take two and four bytes, so you get `[ 6 ]`. Try `0 Labels &mut Labels.pop` next. The type is right this time. The [runtime](../../src/runtime/storage.rs) finds an empty container and the previous 6 survives.

The [direct Wasm emitter](../../src/backend/direct/sequences.rs) shortens the live prefix on removal. A discarded collection must skip the old last slot, or it could free the string that just moved out. In [the fixture](../../tests/fixtures/sequence-work.kf), `popped` drops the collection and allocates two more strings before reading the old pair. Their lengths still give `2 × 10 + 4 = 24`.

Run `cargo test --locked --test sequences`. For the browser version, compile **Typed sequences** and call `label-size`. It returns 6. Finish [T48 through W48](practice.jsonl) before reading the [checks](checks.md#typed-sequences).

</details>

## 91 · Is zero a missing key?

**Predict.** A frequency table contains A and B. B has never been counted. C has never been registered. What should a membership test say about each? After updating A in a full map, which key comes first?

Start `kforth repl --stdlib maps`. In the playground you can attach **Libraries → Add Maps**, run `use: Maps` in the editor, then enter the remaining lines at the prompt.

```forth
use: Maps
99 2 IntMap &mut "A" string 3 IntMap.put &mut "B" string 0 IntMap.put
&mut "A" string 7 IntMap.put
& 0 IntMap.key-at >r & r> IntMap.get
swap & "B" string IntMap.has?
swap & "C" string IntMap.has? nip
```

<details>
<summary>Trace the map and the two flags</summary>

The rightmost item is on top. Here `m` stands for one map owner. The terminal shows `Maps::IntMap(2/2)`.

| After | Stack | What happened |
| --- | --- | --- |
| First two puts | `99 m` | A holds 3 and B holds 0. |
| Replacement | `99 m` | A still precedes B and now holds 7. |
| `key-at` | `99 m "A"` | An independent copy of the first key leaves the map. |
| `>r & r> IntMap.get` | `99 m 7` | Save the query, borrow the map, restore and consume the query. |
| B membership | `99 7 m -1` | The key exists. Its stored zero has no bearing on the flag. |
| C membership and `nip` | `99 7 -1 0` | The key is absent. Drop the map and keep both flags. |

A familiar Forth table might store one key address and one integer per entry. Using zero as an empty marker would lose B. Here the [search](../../src/runtime/storage.rs) returns an optional position. The flag comes from finding that position. The index alone does not tell us the stored value.

</details>

**Try it.** Enter each line separately in the same session. Predict what fails and what `.s` prints. Recover the text and leave its byte length followed by the new entry count.

```forth
clear
1 StringMap &mut "id" string "é🙂" string StringMap.put
& "id" string StringMap.get
.s
```

<details>
<summary>Repair, implementation and evidence</summary>

The [checker](../../src/checker/records.rs) rejects `StringMap.get`. A shared read would copy an owner. No lookup runs and `.s` prints `[ Maps::StringMap(1/1) ]`. Use `&mut "id" string StringMap.remove & len nip swap & len nip`. The result is `[ 6, 0 ]`. The text moves out once, its two characters occupy six bytes, and the map is now empty.

Try a second removal on a fresh empty map with `0 StringMap &mut "id" string StringMap.remove`. Its effect checks. The runtime now reports a missing key. The stack still holds 6 and 0.

The [direct Wasm emitter](../../src/backend/direct/sequences/maps.rs) shifts later entries left after a removal. Trace removing A from [A, B, C, D]. Starting at the left lets B move before C overwrites its old slot. The [fixture](../../tests/fixtures/map-work.kf) reads back the three remaining values as 234.

Run `cargo test --locked --test maps`. In the playground compile **Examples → Ordered maps** and call `first-score`, `has-zero` and `missing`. Expect 7, −1 and 0. Try [T49 through W49](practice.jsonl) before checking the [answers](checks.md#ordered-maps).

</details>

## 92 · What can the callback see?

In `kforth repl --stdlib sequences --stdlib maps`, enter one line at a time. In the playground, choose **Examples → Word frequency** and press **Run**. Enter `clear` in the console and skip both `use:` lines below. The playground stack panel shows the top value first. In the traces below it is on the right.

**Predict the stack.** Which value does `10 *` multiply? Does 99 survive?

```forth
use: Sequences
[ { swap 10 * + } ] make fold-ints encode
99 3 7 int-pair 1 encode
```

<details>
<summary>Trace the first step</summary>

The result is `[ 99, 137 ]`. The seed 1 becomes 13, then 137. The loop in [sequences.kf](../../stdlib/sequences.kf) holds the sequence owner `s`. The top is on the right in both columns.

| After | Data stack | Return stack |
| --- | --- | --- |
| `swap 0 >r` | `99 1 s` | `0` |
| successful loop test | `99 1 s` | `0` |
| `& r@ Ints.at` | `99 1 s 3` | `0` |
| `swap >r` | `99 1 3` | `0 s` |
| `splice step` | `99 13` | `0 s` |
| `r> r> 1+ >r` | `99 13 s` | `1` |

At `make` the [checker](../../src/checker/quotation.rs) gives the quoted body two integers and an empty return stack. It must return one integer. Like a traditional Forth loop, the implementation can park an index with `>r`. Here the callback cannot use `r>` to take the loop's saved values. The temporary loan for the indexed read has already ended.

Remove `swap` from the quotation and give the word a fresh name. It still checks. Now each step multiplies the incoming item by ten. The seed becomes 31 and then 101. Addition alone would hide the mistake.

</details>

**Try a failing visit.** Predict which line fails before any input exists. Can you still use the sequence after a successful visit?

```forth
clear
[ { >r &mut r> Ints.push } ] make each-int walk
[ { . } ] make each-int walk
3 7 int-pair walk sum
.s
```

<details>
<summary>Check the diagnosis</summary>

The first `make` fails. Saving the only input leaves nothing to borrow with `&mut`. The failed definition does not reserve `walk`. The second version prints `3 7` and returns the owner so `sum` can consume it and leave `[ 10 ]`. To append, wait until `walk` returns and use a sequence with spare capacity.

In [sequence-sum.kf](../../examples/sequence-sum.kf), the quoted body uses `' step execute`. The token carries the declared input and output types of `step`, so the checker can check the call before the loop runs. Starting at zero, the three readings give 3, 37 and 368. The sum gives 8.

</details>

**Count two distinct tokens.** Which line fails at run time? What count survives? Repair the table so both tokens fit, then read the count at the first key.

```forth
clear
use: Maps
1 IntMap "café" string tally "café" string tally
"茶" string tally
.s
& "café" string IntMap.get nip
```

<details>
<summary>Repair and evidence</summary>

The second occurrence of `café` fits because it updates the same key. Adding `茶` requires a second slot. The failed submission leaves `[ Maps::IntMap(1/1) ]` and the lookup gives 2. Reserve two slots.

```forth
clear
2 IntMap "café" string tally "café" string tally "茶" string tally
& 0 IntMap.key-at >r & r> IntMap.get nip
```

This gives `[ 2 ]`. In [word-frequency.kf](../../examples/word-frequency.kf), the input is a sequence of owned strings. Popping immediately would visit `茶` first. Reversing once lets each pop deliver the earliest remaining token. The [work calculation](../tech-direction/standard-library.md#how-much-work-fits) explains why a table of distinct keys can exhaust the work budget even with spare slots.

Run `cargo test --locked --test algorithms`. In the playground compile **Examples → Sequence sum** and call `order`. Compile **Examples → Word frequency** and call `first-count`. Compare the results with the traces above. Try [T50 through W50](practice.jsonl) before reading the [answers](checks.md#collection-algorithms).

</details>
