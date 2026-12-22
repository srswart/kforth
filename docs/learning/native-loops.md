# Where does a value go on the next loop trip?

Use the [14-case exercise](../../tests/bench/native-loops.kf). It starts with a signed quotient and uses distinct values so a lost register copy becomes visible in the answer. Choose the target for your host.

```sh
cargo build --release --locked
cli=target/release/kforth
t=arm64-macos-direct
"$cli" test tests/bench/native-loops.kf
for level in 0 1; do
  "$cli" test tests/bench/native-loops.kf --target "$t" --opt="$level"
done
```

1. Predict `-7 quarters` from the body `3 4 */`. Copy the fixture to a temporary file, change just the expected answer to `-6`, and run it again. Which calculation would produce that answer?
2. In `1 2 3 1 rotate-trips`, the last input counts trips. Draw the other three values in stack order before and after `rot`, then run the arithmetic after `REPEAT`. What goes wrong if three physical registers are overwritten in source order?
3. Run the zero-, one- and two-trip cases of `pressured-pairs`. Which value lives on the return stack? Why would passing just the two-trip case give weak evidence that a swap really happened?
4. Inspect `invariant-loop` in the [register fixture](../../tests/bench/native-registers.kf). Could the compiler reuse the register holding the original 7 immediately after the last written `r@`? Compare this with the register holding the old xorshift state.

The checker names the values reaching a loop header and the values fed back to it. The native compiler chooses physical homes and emits machine instructions for transfers that remain. At runtime a Forth programmer sees the same stack effects whichever homes the compiler chose. [Worked traces and answers](native-loops-answers.md) · [Performance and correctness evidence](../evaluations/native-loop-efficiency.md)
