# Follow a live value through native code

A knotforth word specifies what crosses its stack boundary. The checker assigns identities and types to the values used by each instruction. The native emitter can keep an i32 in a register while its identity is live. A Buffer owner keeps its addressable home. The language still observes the same stack, contracts, execution tokens and instruction budget. Traditional Forth often implements the data stack directly with a stack pointer. Here a native register can hold a value even while its logical position is below another word's inputs.

## Trace a call

Read `mixed-entries` in the [fixture](../../tests/bench/native-registers.kf). Predict the result of `5 mixed-entries`. The word puts 7 below 5 and calls `narrow-sum`. That word supplies 3 and 4 to `wide-sum`. After the two additions the stack is `7 12`. In `guarded-add`, `depth` sees both values, so the stack becomes `7 12 2`. The remaining additions leave 21.

At level one a direct call to an eligible scalar word can pass arguments in registers. The three-input word uses the memory entry. Both paths carry the hidden caller depth, and both return a status. The [independent C caller](../../tests/bench/native_registers.c) repeats the call with ten more cells represented by its incoming depth. Predict its result and what an invalid argument does to the caller's result slot.

## Exercise

Run these commands from the repository root. On GNU/Linux substitute the direct target for the local architecture.

```sh
cargo build --release --locked
for level in 0 1; do
  target/release/kforth test tests/bench/native-registers.kf --target arm64-macos-direct --opt="$level"
done
sed 's/5 mixed-entries -> 21/5 mixed-entries -> 31/' tests/bench/native-registers.kf > /tmp/kforth-native-depth.kf
target/release/kforth test /tmp/kforth-native-depth.kf --target arm64-macos-direct --opt=1
python3 tests/bench/native_registers.py --json /tmp/kforth-native-registers.json
```

1. Explain the different result in the C caller. Which instruction observes the extra ten cells?
2. Trace `-1 shared-flag` and `1 shared-flag`. Could the emitter replace both comparisons with just a branch?
3. The pressure word takes twelve inputs. Predict the result at caller depth zero, then change the last input to zero. What must survive both exits?
4. In `invariant-loop`, 7 is on the return stack and `r@` reads it once per iteration. Which later instructions could corrupt the next iteration if the allocator used only the last textual read?

[Answers and observed output](native-optimization-answers.md) · [Release measurements](../evaluations/native-optimization.md)
