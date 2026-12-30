# What crosses a native call?

A native-direct word produces two observations. The machine return value carries status and an output slot carries the knotforth result. Start with the working reference backend and predict both streams. On GNU/Linux, try the same words with the machine-specific target after running the reference.

From the checkout root, predict the final stack for `3 4 + dup *`. Then predict the command result, exit status and both output streams when a word emits a line before returning 7.

```sh
cargo build --locked
exe=$(target/debug/kforth build examples/math.kf --target native) && "$exe"
exe=$(target/debug/kforth build tests/fixtures/output.kf --target native) && "$exe"
python3 tests/linux_direct/commands.py native
```

If an assembly port returns 49 in its status register and leaves its output slot untouched, which check would fail first? Which additional observation tells you that a successful file is an x86-64 Linux executable? On each matching Linux host, repeat the smoke with `arm64-linux-direct` or `x86_64-linux-direct`. Then build `tests/fixtures/invalid-shift.kf` and inspect the program with `readelf -h -l -d`. Predict whether it fails during source checking, linking or execution, and what a shift of 32 should do. See the [worked answers](linux-native-direct-answers.md).
