# Phase 12A · Safe concurrency

Use the terminal or browser prompt for each example. Start with an empty session. The top of the stack is on the right.

## 49 · Which word could run?

A traditional Forth execution token tells an interpreter where to jump. knotforth also checks its stack effect. A worker needs another guarantee. Following its calls must never reach the parent’s mutable state.

```forth
3 variable x
: add-x ( i32 -- i32 ) x @ + ;
: square ( i32 -- i32 ) dup * ;
4 ' square spawn join
```

Trace the last line. The parent holds `[4, xt(square)]`, then `[Task<i32>]`. The worker gets `[4]`, then `[4, 4]`, then `[16]`. The parent gets `[16]` after the join. A record containing a String can also move, even though `dup` would have to copy its owner. A borrowed record must stay home until the loan ends.

**Exercise.** Try `4 1 if ' square else ' add-x then spawn join`. What does changing the flag fix?

<details><summary>Answer and evidence</summary>

Neither flag works. The branch merges two quotes into one slot. Following either potential edge must be safe. Replace the entire choice with `' square` or use `execute` in the parent. Run `cargo test --test tasks worker_` and follow the reverse edges in [workers.rs](../../src/checker/workers.rs).

</details>

## 50 · One handle, one join

```forth
: square ( i32 -- i32 ) dup * ;
77 10 ' square spawn 20 ' square spawn join swap join +
```

Read `h10` as the handle for the first task. From `[77,h10,h20]` the first join leaves `[77,h10,400]`. Swapping and joining gives `[77,400,100]`. The last addition leaves `[77,500]`. The children each start with one value. Neither can see 77. A Forth return-stack shuffle like `>r r>` moves the handle. A second owner via `r@` would make it possible to join twice.

**Exercise.** Change `+` to `swap -`. Then try `3 ' square spawn 1 if join then`. Which failure can be predicted without running either child?

<details><summary>Answer and evidence</summary>

The arithmetic leaves −300 above the prefix. The conditional fails before execution because one arm leaves an integer and the other a handle. Put `join` after `then` instead. Run `cargo test --test tasks linear_handles` and `cargo test --test tasks child_fault`. The latter checks a different boundary. A child divides by zero at runtime, so its parent discards a tentative cell write and output and reaps every outstanding job.

</details>

## 51 · Where an owner goes

```forth
: loud ( String -- String ) &mut "!" push ;
"hi" string clone ' loud spawn join
```

Trace `["hi","hi"] → ["hi",h] → ["hi","hi!"]`. The checker permits the move of one owner. [Payload](../../src/runtime/worker.rs) unwraps an unshared Rust allocation or copies a snapshot that the parent still needs for rollback. The new interpreter frame builds its own local reference counts. A Rust `Send` value can move between threads. A `Sync` value also allows shared references across threads. The worker needs only the first guarantee for its payload.

**Exercise.** Compare `KFORTH_WORKERS=1 cargo test --test tasks` with `cargo test --lib overlap_and_select`. Which test establishes simultaneous work? Try removing `clone` in the prompt.

<details><summary>Answer and evidence</summary>

Only the gated test proves overlap. It observes two different thread IDs before releasing either job. A one-thread limit allows the parent to run another job inline. With `clone` removed the parent receives just `"hi!"`. To make the move illegal, use `& swap` in place of `clone`.

</details>

## 52 · The browser can wait

```forth
: sq ( i32 -- i32 ) dup * ;
3 variable cell-x
cell-x @ 1+ cell-x ! 65 emit
10 ' sq spawn 20 ' sq spawn join swap join +
```

Run this as one editor submission. Two isolated Wasm instances receive the definitions ending at `cell-x` and a typed input each. Neither receives the cell's current contents. The first unresolved join returns a batch request. While the page waits, the committed stack and output are still unchanged. The adapter retries with results in spawn order, even if the second message arrives first.

**Exercise.** Enter `cell-x @` after Run. How many copies of A appear? What would happen if the adapter replayed against its tentative state?

<details><summary>Answer and evidence</summary>

The stack reads `[500,4]` and the console shows one A. Publishing intermediate effects could increment twice or duplicate output. Run `python3 web/build.py` then `python3 tests/task_browser.py`. The test delays genuine worker messages, filters the dictionary and resets before delivering an old reply. A synchronous compiled Wasm export has no JavaScript continuation. It completes the work cooperatively before returning its integer.

</details>

## 53 · A full channel

```forth
"first" string channel "second" string send >r
recv swap r> join close recv swap close
```

Run both lines **together** in the editor. The first owner enters the single queue slot. The stack holds a receiver and a sender. Sending the second owner consumes the sender and returns a pending send. Save it on the return stack. The first `recv` gives `[receiver,"first"]` and moves the blocked message into the empty slot. Restore and join the send, close its sender and receive the second string. Closing the receiver leaves two independent owners in order. A task handle can stand in for a message. The receiver then waits for its result.

**Exercise.** Try `1 channel 2 send join close close`. What is the smallest change that lets the sender finish? What happens if you close the receiver first?

<details><summary>Answer and evidence</summary>

Take the first message before joining. Use `1 channel 2 send >r recv drop r> join close recv swap close` to get 2. Joining immediately would leave the only receiver stuck behind that join. The scheduler reports deadlock. With `swap close join close` in place of `join close close`, closing wakes the blocked sender with a closed-peer error. Run `cargo test --test channels` and `cargo test --lib cancelled_sends`.

</details>

## 54 · A test that can catch a reversal

```forth
: sq ( i32 -- i32 ) dup * ;
10 ' sq spawn 20 ' sq spawn join swap join swap -
```

On a fresh stack the two joins leave `[400,100]`. The last swap gives `[100,400]`. Now `-` consumes the right operand first and leaves −300. Compare that with the sum of the same squares. You can reverse both arguments and still get 500.

**Exercise.** Remove just the last `swap`. Which output should a test reject? Can either answer establish that separate CPUs did the work?

<details><summary>Answer and evidence</summary>

The changed program produces +300. The [host suite](../../tests/hosts.py) builds this wrong version and requires the arithmetic oracle to reject it. A sequential interpreter could produce the right answer. Only an independent concurrency probe like the two-thread gate in lesson 51 can demonstrate overlap.

</details>

Try the eight v0.11.0 [practice prompts](practice.jsonl) before opening the [answer key](checks.md#phase-12a--v0110).
