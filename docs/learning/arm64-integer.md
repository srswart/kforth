# Trace an integer command on Apple Silicon

Build the checkout with `cargo build --locked`. The compiler assigns each checked integer a numbered value slot, including values saved on the knotforth return stack. A generated word receives its caller’s context, arguments, result address and hidden stack depth. Its ARM64 return register carries success or failure. Compare the two paths through this program.

```forth
: decide ( i32 -- i32 ) 3 < 42 and ;
: main ( -- i32 ) 2 decide ;
```

1. Trace the stack after `3`, `<` and `and`. Would changing the machine comparison to return 1 affect an ordinary `IF`? Would it change this command?
2. Insert `65 emit` before `2 decide`. Predict the bytes on stdout and stderr separately. Now replace `2 decide` with `1 0 /`. Where did the A go?
3. In [the loop fixture](../../tests/fixtures/direct-loops.kf), trace `3 7 2 flip-n`. Predict the subtraction result if the compiler copied directly from one header slot to the other in sequence.

Run this exercise from the checkout on Apple Silicon with the Command Line Tools installed. Each run uses its own scratch directory.

```sh
(
  set -eu
  cli=$PWD/target/debug/kforth
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  cd "$work"
  for body in '2 decide' '65 emit 2 decide' '65 emit 1 0 /'; do
    printf ': decide ( i32 -- i32 ) 3 < 42 and ;\n: main ( -- i32 ) %s ;\n' "$body" > exercise.kf
    exe=$("$cli" build exercise.kf --target arm64-macos-direct)
    status=0
    "$exe" >out 2>err || status=$?
    printf 'exit %s, stdout bytes ' "$status"
    od -An -tx1 out
    cat err
  done
)
```

Compare your predictions with the [worked answers and verification commands](arm64-integer-answers.md).
