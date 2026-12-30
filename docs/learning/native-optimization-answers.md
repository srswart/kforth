# Native optimization exercise answers

1. The C caller gets 31. The innermost depth is 12, so the additions give 12 + 12 + 7. A negative argument fails the narrow word's precondition. The adapter returns a failure status and preserves the caller's original result slot. In the compiled kforth test the incoming depth is zero. The deliberately wrong expected value produced `expected [31], actual [21]`, with six checks passing and one failing. The original passed all seven checks at each level.
2. A true knotforth comparison yields −1. The duplicate consumed by IF leaves −1 behind, so adding 5 yields 4. A positive input leaves 0 on the false path. A flag consumed only by IF can become a machine comparison and branch. This example also needs the integer. The [branch selector](../../src/backend/arm64_macos/branches.rs) counts uses and refuses a branch entered from a second control-flow edge.
3. Integer division of 11 by 12 gives zero. The remaining inputs sum to 55 and the local depth contributes one, yielding 56. With the ten-cell C prefix the same word yields 66. With divisor zero it traps. On both exits the caller retains its full-width callee-saved registers. On the failure exit the result sentinel stays −123456. Removing a restore made the C test exit 2 on all three native targets. An ordinary numerical assertion would miss that corruption.
4. The arithmetic, shuffles and loop test after the read can allocate temporaries. The next back edge reaches the same `r@` again. The [allocator](../../src/backend/arm64_macos/allocation.rs) extends the saved input's interval through that edge. Three trips add 7 three times. Its focused unit test also checks that later temporaries cannot take the saved register.

To inspect the generated assembly, run the ignored generator in its own directory. In `11.s`, follow the jump at `kf_entry_v1` to the pressure word. Its entry saves full-width registers, loads twelve input cells and writes the excess to stack homes. Follow its division failure and ordinary return to the same restore sequence.

```sh
dir=$(mktemp -d)
KF_REGISTER_DIR="$dir" cargo test --locked --lib write_native_register_controls -- --ignored
ls "$dir"
```
