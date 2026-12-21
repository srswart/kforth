# Bowling review answers and evidence

| Input after seven | Saved result, pins down | Faulty result, pins down |
| --- | --- | --- |
| Four | −2, 7 | 0, 11 |
| Three | 0, 10 | 0, 10 |

At the comparison in the saved body, the operands are four and the three standing pins. The comparison succeeds and the rejection branch drops the roll before any store. The replacement compares four and ten, takes the other branch and stores eleven. Both branches have the declared integer result. Reversing case order gives the same answers because the review runner clones fresh state for every case. An automated walkthrough checks these outcomes. A developer’s ability to diagnose the mistake without coaching still needs a human walkthrough.

In the two request bodies the differing character is at byte 12, with actual byte 52 for `4` and expected byte 51 for `3`. The portable comparison returns −1 for equal buffers and the shorter length for an otherwise identical prefix. `utf8@` reads one octet even in the middle of a UTF-8 character. A prefix ending there cannot form a valid String.

`Text::decimal` retains a nonpositive magnitude, so formatting −2147483648 never requires the unrepresentable positive value 2147483648. For a fixed spelling test, convert both the result and the literal `"-2147483648"` to buffers and compare them. The parser accepts an optional ASCII sign followed by one or more ASCII digits, including leading zeroes. It rejects whitespace, trailing junk and overflow. Unpacking `ParsedDecimal` gives `0 -1` for zero and `0 0` for invalid input.

## Reproduce the local checks

```sh
cargo test --workspace --locked --offline
cargo build --locked --offline
python3 tests/cockpit_terminal.py target/debug/kforth
target/debug/kforth test examples/ranges.kf --stdlib bytes --stdlib text
for target in native wasm wasi wasm-direct; do
  target/debug/kforth test examples/ranges.kf --stdlib bytes --stdlib text --target "$target"
done
```

The range fixture passed 20 assertions on each runner. The terminal test opened a real pseudo-terminal, edited a word, compared two isolated runs, stepped, published to a disposable caller, resized the terminal and quit. The Rust cockpit tests also exercised a recorded model response, an external edit during generation, a conflicting save and an exact byte mismatch. Generated responses used a test transport.

## Compare with the application

Consumer checkout `../083-wasm-test` at `3f84c43`. Run from the kforth checkout. This builds a temporary caller containing the application's original examples and laws plus one handwritten assertion. It calls the real scorer once for the impossible second roll and observes both its reply and status.

```sh
work=$(mktemp -d)
{ echo 'use: Bytes'
  cat ../083-wasm-test/src/scorer/main.kf
  cat <<'KF'

test: readable-handler
    T{ r#"{"rolls":[7,4]}"# string from-text handle
       r#"{"error":"too_many_pins","roll":1}"# string from-text first-difference status -> -1 422 }T ;
KF
} > "$work/bowling.kf"
target/debug/kforth test "$work/bowling.kf" --stdlib bytes
for target in native wasm wasi wasm-direct; do
  target/debug/kforth test "$work/bowling.kf" --stdlib bytes --target "$target"
done
```

All five runners reported **130 passed, 0 failed**, including the original generated checks and the exact reply comparison. This exercises kforth’s handler. The HTTP adapter’s oversized-body and read-error branches, universal trap freedom, and instance reuse under `wash dev` remain separate questions.

In a scratch project with `stdlib/bytes.kf` inlined before the consumer, the cockpit ran `r#"{"rolls":[7,4]}"# string from-text handle => utf8 {"error":"too_many_pins","roll":0}`. The deliberately wrong expectation produced **FAIL at byte 32**, expected 48 (the digit 0), actual 49 (the digit 1). A separate raw literal containing an actual zero byte also preserved that byte through conversion on all five runners.

The local workspace suite passed 405 tests, strict Clippy passed, and the web engine checked for `wasm32-unknown-unknown`. The Tree-sitter grammar passed its five corpus cases. Two new CFUNotes capture the byte-comparison decision and the repeated bowling control. The existing solution-verifier note was re-anchored after extracting the shared check. The three advance records contain five review questions each.
