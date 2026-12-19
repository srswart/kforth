# Phase 12A · Safe concurrency

Use the terminal or browser prompt for each example. Start with an empty session. The top of the stack is on the right.

## 49 · Which word could run?

A traditional Forth execution token tells an interpreter where to jump. kforth also checks its stack effect. A worker needs another guarantee. Following its calls must never reach the parent’s mutable state.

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
