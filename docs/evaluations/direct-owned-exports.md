# Direct Wasm exports on the bowling scorer

On December 21, 2026, the installed CLI built the downstream scorer on both Wasm targets. Both passed its 129 checks, used its existing WIT, and returned identical reply bytes. On one core instance per target, a game scored 167 (status 200), an impossible pair of rolls returned `{"error":"too_many_pins","roll":1}` (422), and the original game scored 167 again (200). The four-call owned interface took a median 7.38 µs on direct Wasm and 19.29 µs on Rust-backed Wasm on this laptop. These measurements cover a local core host. The WIT check used Wasmtime. End-to-end HTTP in wasmCloud was outside this run.

## Where the time went

The old direct wrapper gave every exported word a transaction. Entry copied cell and slot metadata into a working table. On success it packed **every occupied named buffer's bytes** into the inactive snapshot, rebuilt the descriptors and switched the committed bank. That last copy explains why even a constant word slowed down. Strings, sequences and maps live in scratch. The 8 KiB output area is managed separately.

The new wrapper checks the transitive calls of each word at compile time. A possible persistent write, execution-token dispatch or spawn retains the transaction. Other wrappers read the committed bank and skip the two copies. Rust-backed Wasm preserves rollback by cloning its saved store and publishing the draft only on success. Cloning the store shares buffer payloads until mutation. [Direct transactions](../tech-direction/storage.md#direct-wasm-transactions) · [Rust-backed wrapper](../../src/backend/mod.rs) · [Buffer ownership](../../src/runtime/storage.rs)

Each cell below reports `status / plain` in nanoseconds per call. The baseline CLI came from `66a2bb5`. Figures are medians of three Node processes per size and target, with 10,000 warm-up and 100,000 timed calls per word per process.

| Named buffer bytes | Direct before | Direct after | Rust-backed after |
| ---: | ---: | ---: | ---: |
| 0 | 14 / 14 | 8 / 9 | 25 / 26 |
| 64 | 27 / 29 | 8 / 8 | 25 / 27 |
| 4,096 | 1,053 / 1,049 | 8 / 8 | 25 / 26 |
| 65,536 | 16,282 / 16,067 | 8 / 8 | 24 / 26 |

The original 81-call integer interface still writes each incoming byte separately. One replay of the downstream benchmark measured 148.00 µs per game before and 133.79 µs after on direct Wasm (Rust-backed, 5.33 and 5.25 µs). After the change, direct `run` took 1.63 µs and `status` took 0.04 µs on this fixture. A possible writer still repacks all live buffer payloads on successful return.

The owned scorer takes the whole body at once. For the same 17-roll game, the host allocated the input, called `handle`, copied the reply, called post-return and read `status`. The four core calls share one instance. Each Node process warmed up with 3,000 games and timed 20,000 games. Timings include the host's byte copies and exclude startup, JSON encoding of the fixed input, component lifting and transport.

| Backend | Core size (bytes) | Median µs per game in each of three processes |
| --- | ---: | --- |
| wasm-direct | 9,830 | 7.375, 7.458, 7.292 |
| wasm | 114,032 | 18.625, 19.333, 19.291 |

## Worked answer

In the [fuel test](../../tests/direct.rs), writing 37 succeeds and makes a new bank current. The next writer stages 99 but traps on division by zero before switching banks. A helper that fetches the cell must read **37**. Reading the working table would wrongly return 99. Both the helper-backed reader and the constant word consume identical fuel to their own smaller-buffer runs at all four sizes. The same test on the old backend exhausted its 1,000-unit allowance.

A successful owned result has a different lifetime. At the raw boundary, copy the reply bytes, call the matching `cabi_post_handle(record)`, then call `status`. An early scalar call or the wrong post-return traps and the original result remains readable. The [core host fixture](../../tests/components/core.cjs) exercises these sequences and checks recovery after a failing writer, malformed text and a result whose final storage commit failed. The WIT host performs post-return for its caller.

## Follow-up on padded requests

The scorer at `57e3c7f` can exhaust its instruction allowance while scanning legal JSON whitespace. The 1 MiB ABI limit governs whether a Buffer can enter the component. A second limit governs how much knotforth work `handle` can perform after entry. Both compiled paths debit each executed checked instruction, including instructions in parser helpers. [Shared step limit](../../src/runtime/tasks.rs) · [Rust-backed emission](../../src/backend/mod.rs) · [Direct emission](../../src/backend/direct.rs)

Temporary local diagnostic builds exposed `tasks::usage()[0]` on Rust-backed Wasm and the spent portion of the direct guest’s instruction counter on direct Wasm. The host read each counter immediately after a successful `handle`, before `status` started a new call. Both targets gave the figures below with their original meters and parser.

| Valid request | Response status | Checked instructions |
| --- | ---: | ---: |
| Two zero rolls | 200 | 2,920 |
| Same request plus one space | 200 | 2,977 |
| Same request plus eight spaces | 200 | 3,376 |

Each pass through `skip-space` calls the words that fetch the position, take the body from its slot, inspect it, restore it, test the byte and advance. The measured cost accounts for the reported boundary at the 100,000-step ceiling. A parser that rejects the first byte skips that loop. The empty HTTP 500 is the caller's observation. This diagnostic used successful core calls offline.

### Parser repair

The scorer now uses the metered `bspan` primitive for JSON whitespace, leading zeros and saturated digit runs. Its exact-reply fixture passes 10 cases on each Wasm target, including the original pair of padding lengths, mixed whitespace at the full 1 MiB boundary inside and after the object, and three non-JSON whitespace characters. A following normal game succeeds on the same instance. Run `node tests/scorer/byte-scan.cjs` in the updated bowling checkout with the updated compiler on PATH. The host timings above describe the earlier scorer revision. [Scan exercise and meter boundaries](../learning/byte-span.md)

The normal service build was also wrapped, composed with the Rust HTTP handler, validated and served locally with `wasmtime serve -S cli=y`. The default component uses the Rust-backed scorer. HTTP POST requests of 15, 1,718, 1,719 and 1,048,576 bytes each returned 200 and exactly `{"score":0,"complete":false}`. A final unpadded request succeeded. The direct scorer was checked at the core and WIT boundaries.

## Reproduction

Use the knotforth checkout and sibling bowling checkout (consumer revision `57e3c7f`). The recorded run used Apple silicon, Node v26.13.1, a locally installed knotforth 0.12.0, the Rust wasm32-unknown-unknown target, wasm-tools and Wasmtime. Commands below write artifacts in temporary directories.

```sh
cargo test --workspace --locked --offline
python3 install.py --offline
python3 tests/components/owned.py "$(command -v kforth)" --bowling-project ../083-wasm-test

repo=$PWD
fixtures="$repo/../083-wasm-test/docs/kforth-wasm-direct-repro"
work=$(mktemp -d)
cd "$work"
kforth init .
for size in 0 64 4096 65536; do
  sed "s/^4096 buffer:/$size buffer:/" "$fixtures/small.kf" > main.kf
  for target in wasm-direct wasm; do
    core=$(kforth build --project . --target "$target") || exit 1
    for repeat in 1 2 3; do node "$fixtures/small.js" "$core"; done
  done
done
cp "$fixtures/main.kf" main.kf
for target in wasm-direct wasm; do
  core=$(kforth build --project . --target "$target") || exit 1
  node "$fixtures/bench.js" "$core"
done
cp "$repo/../083-wasm-test/src/scorer/main.kf" main.kf
for target in wasm-direct wasm; do
  kforth test main.kf --target "$target" || exit 1
  core=$(kforth build main.kf --target "$target") || exit 1
  wc -c "$core"
  for repeat in 1 2 3; do node "$repo/tests/components/bowling.cjs" "$core" --bench; done
done
```

To reproduce the before measurements, use a CLI built at `66a2bb5` for the two integer fixtures. The owned fixture requires the updated compiler.
