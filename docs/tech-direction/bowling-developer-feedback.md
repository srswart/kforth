# Writing and testing an HTTP handler in knotforth

**Design input from the bowling service.** At consumer revision `ea4d1c1` in `083-wasm-test`, an owned `Buffer` can cross the Wasm boundary. The friction now shows up on either side of the call: writing down a request, reading it in words, and explaining a failing reply. The observations below come from the scorer, its HTTP adapter, its test generator and the downstream advance records. The proposed work has no assigned phase order.

## The first fixture to simplify

Use the request `{"rolls":[7,4]}`. The expected status is 422 and the expected reply is `{"error":"too_many_pins","roll":1}`. Today a developer can read those strings in `scripts/gen-handle-tests.py`. The generated knotforth constructs the request buffer, calls `handle`, and compares an integer hash of the reply. A second assertion reconstructs the request and checks the status. Running the generator at the recorded revision reproduced all three checked-in test blocks exactly: 29 request bodies, two assertions per body.

**Proposed acceptance case:** write that fixture directly in knotforth, call the handler once, check the status and compare the exact reply bytes. If the reply reports roll 0, show expected and actual text and the differing byte. Keep arbitrary bytes representable even when they cannot be decoded as UTF-8. During migration, compare the handwritten and generated cases against the same consumer revision.

## Language and library decisions

| Friction observed in the service | Proposed experiment and decision criterion |
| --- | --- |
| String literals end at a double quote. `put-score-key` emits nine numeric codes to write `{"score":`. | Try an explicit literal form that can contain quotes. Preserve the meaning of existing literals containing backslashes. Test an empty string, a quoted key, a backslash, and non-ASCII text through parsing, checking and compiled execution. Select the spelling after reading real fixtures side by side. |
| Tests construct buffers one byte at a time. There is no direct way to inspect the bytes of a String or build a Buffer from text. | Start with an ownership-checked UTF-8 conversion and exact byte comparison. Specify whether conversion consumes the owner or borrows it and copies, who owns the output, and how work is charged. Check that `é` yields bytes 195 and 169, that an embedded zero survives, and that a mismatch identifies its offset. Evaluate borrowed byte access separately if callers need inspection without allocating. |
| `put-number` appends decimal digits to the service’s output slot for nonnegative inputs. | Use it as the consumer example for the already planned decimal library work. Its replacement should return an owned String, handle zero, negatives and both signed 32-bit endpoints, and produce no terminal output. Use fixed expected spellings as well as round trips. [Decimal conversion advance](../../arrive/systems/081-freecast-core/advances/ADV-STDLIB-006.md) |
| A word has at most one result. Parser helpers keep the request in the `body` slot and the next byte index in `pos`. | Prototype a cursor record containing an owned Buffer and an index. Trace a successful read and an end-of-input read, including how the caller recovers both the cursor and the result. Compare that source with the current implementation before proposing multiple results across the checker, interpreter and backends. Evaluate internal word ergonomics separately from the public Wasm ABI. |

Prioritize literal syntax and text-to-byte conversion together: either feature alone still leaves part of the request fixture encoded by hand. Bring the decimal formatter into the same consumer demonstration. Use the cursor experiment to decide whether the one-result rule warrants a language change. [Current literal and signature rules](prototype-contract.md) · [Text and Bytes library](standard-library.md)

## What the evidence supports

| Claim or path | Evidence reported at the consumer revision | Proposed next check |
| --- | --- | --- |
| `handle` returns a reply without trapping | The service exercised 29 fixture bodies and reported one 300 KB random input under `wash dev`. No law or fuzz campaign covers the general claim. | Define the input domain and execution budget. Run reproducible bounded cases and retain the input and runner for any trap. Report what was exercised. |
| Oversized body → 413; unreadable body → 400 | Both branches are in the Rust HTTP adapter, before it calls the knotforth scorer. Neither branch was observed running. Malformed JSON returning 400 exercises a different path. | At the adapter boundary, compare exactly 1 MiB with 1 MiB + 1 byte. Separately supply a stream that returns a read error. Assert the response and whether the scorer was called. |
| The score stays between 0 and 300 | The downstream record says the law also passed before roll validation. Its 256 generated cases did not expose an excessive score. The explicit games currently guard the limit. | Run the same law against a deliberately incorrect scorer and a fixed input sequence that yields an excessive score in that version. Record whether the generator can produce it and whether the predicate rejects it. |
| Request state is independent | The application resets state on entry. Whether `wash dev` gives each request a fresh instance is unknown. | Run two different requests consecutively on one known instance and compare the second result with a fresh-instance run. Record host instance lifetime separately if it is measured. |

Downstream CFUNote reported five current notes on two files, with zero human affirmations. Two record the limits of the no-trap claim and the score law. Preserve the distinction between a source annotation, an executed case, and human review when displaying evidence. The consumer anchors are `src/scorer/main.kf` and `src/http-api/src/lib.rs`; the experiment records are `ADV-SCORER-004` and `ADV-SCORER-005` in that repository.
