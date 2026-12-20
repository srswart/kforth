# Phase 20 · Editor tools

## 98 · Which edit does this error belong to?

Open [the loan fixture](../../tests/fixtures/loan-error.kf). In an unsaved copy, replace `é` with `🦀` and use Windows line endings (CRLF). Predict which `&` the checker will underline and where it will stop.

```forth
: conflict ( -- )
    "🦀" string &
    swap & drop
    drop ;
```

Run the [workspace example](../../examples/workspace.rs) from a source checkout. It keeps both versions in memory and leaves the file on disk alone.

```sh
cargo run --locked --example workspace
```

### Which loan survives?

<details>
<summary>Trace the checker’s stack from left to right</summary>

Let S be the owner and A and B be two shared references to it. The rightmost value is on top.

| After | Stack | Live loans |
| --- | --- | --- |
| `"🦀" string &` | S A | A |
| `swap` | A S | A |
| second `&` | A S B | A and B |
| first `drop` | A S | A |
| final `drop` | A S | A prevents dropping S |

The second shared borrow is legal. The [loan checker](../../src/checker/loans.rs) points back to the **first** `&`. Replace the second one with `&mut` and the error moves up to that request for exclusive access.

The checker follows abstract values and their identities. A traditional Forth stack trace might show an address in a running program. Here there is no running frame. The checker rejects the definition before a string is allocated by user code.

</details>

### Where should the underline go?

The terminal says the first loan starts at line 2, column 16 in both files. Try subtracting one from both numbers. Which character does the result select in the edited buffer?

<details>
<summary>Compare the bytes and the characters</summary>

In the saved file `&` starts at byte 34, UTF-16 position `(1, 15)`. In the edited one the first line break takes an extra byte and the emoji takes four bytes where `é` took two. The loan now occupies `37..38`. The final `drop` occupies `61..65`.

The CLI counts Unicode scalar values from one. In the edited line the prefix before `&` occupies 18 UTF-8 bytes, 16 UTF-16 units or 15 scalars. Zero-based UTF-16 character 15 selects the preceding space. Select `(1, 16)..(1, 17)` for `&` and `(3, 4)..(3, 8)` for `drop`. Both end positions are exclusive.

The [mapper](../../src/tooling/position.rs) counts a CRLF pair as one line break and rejects its midpoint. To verify a range, convert both ends back to bytes in the same file revision and read that slice.

</details>

### Which result can the editor show?

Replace the last `drop ;` with `swap drop drop ;`. Predict the new stack, then imagine the checker for the broken buffer finishes **after** the repaired one. Finally close the buffer without saving.

<details>
<summary>Follow the two reports and the close</summary>

The repair changes `A S` to `S A`, consumes A, then releases S. The result matches `( -- )`. A current report with zero diagnostics clears the old underlines. A stale report is discarded entirely. Treating both cases as an empty list could erase an error introduced by a newer edit.

Close restores the saved `é` text, including its original problem. The loan starts at byte 34 again. Compare the [two callers](../../tests/tooling.rs) by running `cargo test --locked --test tooling only_current_dependency`. Now the callers stay unchanged and an edit in a shared library makes both fail.

</details>

Try T56, D56, R56 and W56 in the [practice file](practice.jsonl) before reading the [worked answers](checks.md#phase-20--editor-tools). The [workspace contract](../tech-direction/prototype-contract.md#editor-workspace-revisions) covers locked inputs and generated words.
