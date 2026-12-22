# Which instruction fails first?

With the current compiler, compare the two-task Mandelbrot program with a scalar expression. Predict whether the task program fails while checking, building or executing. Predict the output of the scalar expression and the token responsible for failure.

Run on Apple Silicon from the checkout root, or substitute the matching GNU/Linux direct target. The command uses a temporary build directory.

```sh
cargo build --locked
root=$PWD
work=$(mktemp -d)
(
  cd "$work" || exit 1
  cli="$root/target/debug/kforth"
  src="$root/bench/kf/mandelbrot-par.kf"
  "$cli" check "$src"
  exe=$("$cli" build "$src" --target arm64-macos-direct) || exit 1
  KFORTH_WORKERS=0 "$exe"
  printf ': main ( -- i32 ) 1 0 / 99 + ;\n' > fault.kf
  exe=$("$cli" build fault.kf --target arm64-macos-direct) || exit 1
  "$exe"
  printf ': main ( -- i32 ) 1 1 / 99 + ;\n' > valid.kf
  exe=$("$cli" build valid.kf --target arm64-macos-direct) || exit 1
  "$exe"
)
```

Now take the checked body `1 0 / 99 +` on paper. Allow exactly three steps and charge one before each executed instruction. Predict the first fault. Change the allowance to two. Then try reserving all five steps before entering the body. Which predictions change? The small allowances are a proposed policy exercise. [Worked trace and observations](budget-policy-answers.md)
