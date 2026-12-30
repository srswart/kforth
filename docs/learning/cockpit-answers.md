# Bowling review answers and evidence

| Input after seven | Saved result, pins down | Faulty result, pins down |
| --- | --- | --- |
| Four | −2, 7 | 0, 11 |
| Three | 0, 10 | 0, 10 |

At the comparison in the saved body, the operands are four and the three standing pins. The comparison succeeds and the rejection branch drops the roll before any store. The replacement compares four and ten, takes the other branch and stores eleven. Both branches have the declared integer result. Reversing case order gives the same answers because the review runner clones fresh state for every case. An automated walkthrough checks these outcomes. A developer’s ability to diagnose the mistake without coaching still needs a human walkthrough.

In the two request bodies the differing character is at byte 12, with actual byte 52 for `4` and expected byte 51 for `3`. The portable comparison returns −1 for equal buffers and the shorter length for an otherwise identical prefix. `utf8@` reads one octet even in the middle of a UTF-8 character. A prefix ending there cannot form a valid String.

`Text::decimal` retains a nonpositive magnitude, so formatting −2147483648 never requires the unrepresentable positive value 2147483648. For a fixed spelling test, convert both the result and the literal `"-2147483648"` to buffers and compare them. The parser accepts an optional ASCII sign followed by one or more ASCII digits, including leading zeroes. It rejects whitespace, trailing junk and overflow. Unpacking `ParsedDecimal` gives `0 -1` for zero and `0 0` for invalid input.

## Scroll a word list during review

Wheel movement over Words changes the first visible row. The inspector still describes the selected word, even when its row has scrolled off screen. Wheeling over Inspector moves only its text. Clicking a word selects the row at the current list offset and opens its declaration at the top. Resizing the divider rewraps the declaration. Console stack values keep their order throughout.

The [terminal replay](../../tests/cockpit_terminal.py) uses a ten-row viewport. One downward wheel event changes the visible Words range from 1–10 to 4–13. Page Down moves it to 14–23. The replay then scrolls Inspector and checks that Words retained its own offset.

## Plan and try twice

For `3 -> 6`, the planner writes `T{ 3 twice -> 6 }T`. With the fixture body, pushing 3 gives `[ 3 ]`, `dup` gives `[ 3, 3 ]` and `+` leaves `[ 6 ]`. Changing the comparison to expect 9 displays `[ 6 ]  FAIL`. Both expectations describe the same stack *type*. Running the example distinguishes their values.

Planning writes the promise. At generation the verifier checks the candidate against the declared vocabulary, types, examples and applicable laws. The console starts executing the proposed body only after activation. With the recorded body `dup +`, entering `5` leaves `[ 5 ]` and entering `twice` leaves `[ 10 ]`. Another `dup` gives `[ 10, 10 ]`. The next submission, `0 /`, traps and rolls back as a whole. Both tens survive. An isolated example on −2 computes −4 on fresh state and leaves the console stack alone. On saving, the word survives in the solution lock. Both tens belonged to the earlier live revision.

A body of `dup *` gives zero on the zero case too. Even if multiplication were permitted, the three case would return nine. For a new word, choose an example that distinguishes the intended operation from a plausible alternative.

In the 44-column, 12-row replay, four profile rows fit on screen. Scrolling three rows down puts the seventh profile on the fourth visible row. Clicking it selects `demo`. Enter opens its public request. The profile is pinned above the request even after Page Down, so clicking **Change model** returns to the highlighted row. The fixture receives its request when Enter is pressed on the preview.

## Add a model without generating a word

The preview contains a proposed TOML table. Typing `yes` publishes it. Inspecting `practice` reads the saved model and wire settings. A second individual save under `practice` asks for another name. The first table keeps its model ID. No stack entries or word bodies change in this exercise. In the [setup replay](../../tests/model_setup.py), the loopback server sees only catalog GET requests, and the synthetic API key is absent from the saved file and command output.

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

Consumer checkout `../083-wasm-test` at `3f84c43`. Run from the knotforth checkout. This builds a temporary caller containing the application's original examples and laws plus one handwritten assertion. It calls the real scorer once for the impossible second roll and observes both its reply and status.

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

All five runners reported **130 passed, 0 failed**, including the original generated checks and the exact reply comparison. This exercises knotforth’s handler. The HTTP adapter’s oversized-body and read-error branches, universal trap freedom, and instance reuse under `wash dev` remain separate questions.

In a scratch project with `stdlib/bytes.kf` inlined before the consumer, the cockpit ran `r#"{"rolls":[7,4]}"# string from-text handle => utf8 {"error":"too_many_pins","roll":0}`. The deliberately wrong expectation produced **FAIL at byte 32**, expected 48 (the digit 0), actual 49 (the digit 1). A separate raw literal containing an actual zero byte also preserved that byte through conversion on all five runners.

The local workspace suite passed 405 tests, strict Clippy passed, and the web engine checked for `wasm32-unknown-unknown`. The Tree-sitter grammar passed its five corpus cases. Two new CFUNotes capture the byte-comparison decision and the repeated bowling control. The existing solution-verifier note was re-anchored after extracting the shared check. The three advance records contain five review questions each.
