# What does a folded instruction cost?

Predict the data stack after each word of the [exercise](shared-optimization.kf). Which byte should fail with eight command steps? Which physical instructions would you expect to find in a level-one command with unlimited steps?

```forth
: forty ( -- i32 ) 40 ;
: main ( -- i32 ) 3 7 swap - drop forty 2 + ;
```

Traditional Forth stack notation tells us which item sits on top. The knotforth checker also records a type and a local value ID for each operand. A swap changes which ID subtraction reads first. A duplicate of an immutable integer can have two names. A moved Buffer still has a single owner. Branch joins and loop back edges can replace the contents of a local, so an old copy of that local may still be needed after a loop.

Direct compilation at level one can use those facts on a copy of the checked word. The compiler records each original charge, source byte and call or loop polling point before it changes the physical work. A quoted word retains a callable entry. At runtime a finite command still pays along the branch it takes. The source debugger and interpreter continue to show each checked instruction.

From the repository root, select the native direct target for your machine.

```sh
cargo build --release --locked
cli=target/release/kforth
target=arm64-macos-direct
src=docs/learning/shared-optimization.kf
for level in 0 1; do
  "$cli" test "$src" --target "$target" --opt="$level"
  for steps in 8 9; do
    exe=$("$cli" build "$src" --target "$target" --opt="$level" --steps="$steps") && "$exe"
  done
done
```

1. Replace the expected 4 with −4 in a temporary copy. Which operand did that prediction treat as the minuend?
2. Replace the discarded subtraction with `1 0 / drop`. Can a compiler still remove the discarded value's producer? Predict what happens with a two-step limit.
3. Suppose a callee uses `depth` with an extra 7 below its argument. Locate where the inliner adds the call site's prefix in [inline.rs](../../src/optimizer/inline.rs). Which values on the return stack contribute?
4. Compare the constant and variable shift counts in the [linked-binary control](../../tests/bench/optimization.py). Why can one guard disappear? What would a hardware-masked shift of 32 return for input 1?

[Worked answers and evidence](shared-optimization-answers.md)
