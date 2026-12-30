# Which bytes survive a Wasm export?

A knotforth signature tracks a value and its owner. For a component export, WIT describes the value that the host receives. Both Wasm compilers generate the code joining those two interfaces. Ordinary Forth stack manipulation alone cannot establish when a component host has finished reading a result.

## Predict and run

Take the UTF-8 encoding of `é`. Predict the byte values on entry to `reverse-bytes`, then their order on return. Could a `String` contain that result? What does the empty body of `echo-text ( String -- String )` return?

From the knotforth checkout, run the [fixtures](../../tests/components/owned.kf) with Node, wasm-tools, Wasmtime and the Rust target `wasm32-unknown-unknown` installed:

```sh
cargo build --locked
python3 tests/components/owned.py target/debug/kforth
```

To try the two words in your own project, follow the [installed guide example](../llm-guide.md#export-owned-bytes-or-text).

<details><summary>Trace the owners and compare the answers</summary>

1. The host lowers the list into an exchange allocation of two bytes, `C3 A9`. The wrapper takes that allocation, copies its contents into a checked Buffer and releases the input allocation.
2. The loop holds one owner on the data stack. Each read borrows it, returns an integer byte and ends the loan. Each write briefly borrows the owner exclusively. The returned Buffer contains `A9 C3`.
3. The wrapper publishes a pointer/length record for the copy the host reads. Once the host has lifted the list, post-return releases the record and payload. The runtime admits another export after this step.
4. The byte result is `[169, 195]`. It cannot represent a UTF-8 String. The empty text body moves its original owner through the word and returns `"é"`. Reversing characters instead of bytes would leave the accent unchanged and fail the first assertion.

The raw-core test also calls a word that increments a cell before requesting a one-byte prefix of `é`. Predict the cell after the call traps. The prefix would split the encoding, so the generated wrapper drops the draft state. Reading the cell yields 0. Retrying with two bytes succeeds, returns `é` and commits 1.

</details>

## Predict the next read

A direct Wasm instance holds a 64 KiB buffer and a cell. A writer stores 37 and returns. Another writer stores 99 and divides by zero. Predict the result of a reader that calls a helper to fetch the cell. How should its instruction count change if the buffer shrinks to 64 bytes? In a raw core host, what extra step precedes the reader when the last successful export returned a Buffer?

```sh
cargo test --locked --test direct read_only_exports_cost_constant_fuel_after_success_and_rollback
python3 tests/components/owned.py target/debug/kforth
```

[Worked answer and measured evidence](../evaluations/direct-owned-exports.md#worked-answer)

An input can fit the exchange and still require more steps than a call allows. Why would a parser accept a short game but exhaust its allowance reading trailing whitespace? Compare the [scorer measurements](../evaluations/direct-owned-exports.md#follow-up-on-padded-requests).
