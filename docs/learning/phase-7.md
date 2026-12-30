# Lessons 25–28 · Typed storage in knotforth v0.5.0

Start a fresh `cargo run --locked -- repl` session or press **Reset session** in the playground before each lesson. Enter one line per submission. Predict what happens before opening the answers. The rightmost item is on top.

## 25. What does the name push?

```forth
7 constant bonus
3 variable total
total dup @ bonus + swap !
total @ bonus
```

Predict the last two integers. Try `3 bonus !`. Can you see the difference between a location and its current contents using `see total` and `total @`?

<details>
<summary>Trace the location and the value</summary>

| After | Data stack | Value in total |
| --- | --- | --- |
| `total dup` | location, location | 3 |
| `@ bonus +` | location, 10 | 3 |
| `swap` | 10, location | 3 |
| `!` | empty | 10 |
| `total @ bonus` | 10, 7 | 10 |

The [parser](../../src/syntax/mod.rs) recognizes a literal, a declaration keyword and a name at the start of an entry. The [checker](../../src/checker/mod.rs) gives `total` the output type `Cell<i32>`. Both copies identify one location. The runtime stores the new number exactly once. The constant pushes a plain `i32`. At `!` that number cannot serve as a location, even if it happens to match a slot index. Traditional Forth address arithmetic cannot construct a knotforth cell.

`see total` shows the original `3 variable total` even after the write. Use `total @` to get 10. Try `cargo test --test storage integer_cells`.

</details>

## 26. Which instruction ends the loan?

```forth
4 buffer & >R &mut 3 42 b! R> drop
```

Predict where checking stops. Repair the code by moving two words. Read bytes 3 and 2 and leave their values on the stack.

<details>
<summary>Follow a loan across both stacks</summary>

The first shared loan stays live on the return stack. [Loan checking](../../src/checker/loans.rs) rejects `&mut` before allocating anything. Move `R> drop` just before `&mut`.

```forth
4 buffer & >R R> drop &mut 3 42 b! & 3 b@ swap & 2 b@ nip
```

| After | Data stack | Return stack |
| --- | --- | --- |
| `4 buffer & >R` | owner | shared loan |
| `R> drop` | owner | empty |
| `&mut 3 42` | owner, exclusive loan, 3, 42 | empty |
| `b!` | owner | empty |
| `& 3 b@` | owner, 42 | empty |
| `swap & 2 b@ nip` | 42, 0 | empty |

The write consumes the exclusive loan. Each read consumes a shared loan. The neighboring byte keeps its initial zero. `nip` releases the owner. Replacing `&mut` with `&` fails type checking. Replacing 42 with 256 passes checking but fails the [runtime range check](../../src/runtime/storage.rs). Try `cargo test --test storage buffer_loans`.

</details>

## 27. Where does an owner live between prompts?

```forth
3 variable n
4 buffer: data
data take-buffer &mut 3 42 b! data !
9 n ! data take-buffer &mut 3 99 b! &mut 4 1 b! data !
n @ data take-buffer & 3 b@ swap data !
```

The fourth line fails. What is the exact stack after the fifth line? Repair the index on the failed line, then repeat the probe. What changes if you enter `clear` while the owner is on the stack?

<details>
<summary>Repair the off-by-one write and check both values</summary>

A four-byte allocation has indices 0 through 3. The failed submission updated a tentative cell and a private copy of the bytes. The final `data !` was never reached. The [session](../../src/repl/mod.rs) discards that attempt, including the tentative vacancy. The probe returns `[ 3, 42 ]`. After reading, `swap` exposes the owner above the byte, so `data !` can return it.

```forth
clear
9 n ! data take-buffer &mut 3 99 b! &mut 2 1 b! data !
n @ data take-buffer & 3 b@ swap data !
```

Expect `[ 9, 99 ]`. `data take-buffer` followed by `clear` releases the moved owner. Now the slot is vacant. `4 buffer data !` fills it with a fresh zeroed allocation. `reset` forgets the declaration too. Try `cargo test --test storage named_buffers`.

</details>

## 28. Can the checksum miss a bug?

Run **Examples → Cells and buffers**. Predict the byte order, the sum and the effect of editing the two index calculations. The same loop appears in [examples/storage.kf](../../examples/storage.kf).

```forth
4 constant count
0 variable sum
4 buffer: data
data take-buffer count
BEGIN dup 0> WHILE
  >R &mut R@ 1- R@ b!
  & R@ 1- b@ sum @ + sum !
  R> 1-
REPEAT drop data ! sum @
```

For a multiline loop enter the code in the editor and use **Run**. Replace **both** occurrences of `R@ 1-` with `count R@ -`. Compare the stack and preview before and after. How could you test a buffer larger than the visible preview?

<details>
<summary>Check the order independently of the sum</summary>

| Saved count | Original index | Written byte | Running sum |
| --- | --- | --- | --- |
| 4 | 3 | 4 | 4 |
| 3 | 2 | 3 | 7 |
| 2 | 1 | 2 | 9 |
| 1 | 0 | 1 | 10 |

The original preview is `1 2 3 4`. The changed indices run forward, producing `4 3 2 1`. Both sums are 10. The compiled example exports `first` and `last` for separate probes after `checksum`. The [host tests](../../tests/hosts.py) expect 1 and 4. The [browser tests](../../tests/browser.py) also verify rollback, fresh sessions and a 16-byte preview cap.

Use `data take-buffer & 3 b@ swap data !` in the console to probe index 3. Change 3 to a known valid higher index for a longer allocation. The view contains a copy of the first 16 bytes at most. Editing the copy cannot write into the session.

</details>

Try the eight v0.5.0 [practice prompts](practice.jsonl) before reading the [checks](checks.md#phase-7--v050). See the [storage contract](../tech-direction/storage.md) and [four advances](../roadmap.md#phase-7).
