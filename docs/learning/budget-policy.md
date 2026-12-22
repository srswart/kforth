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

## Can a failed build pass the benchmark?

Predict the exit status for each invocation. Which implementation actually produced a checksum? The compiler override applies only to kforth.

```sh
KFORTH=/usr/bin/false python3 bench/run.py --runs 1 --no-python xorshift
KFORTH=/usr/bin/false python3 bench/run.py --strict --json /tmp/failed-build.json --runs 1 --no-python xorshift
```

## Can a worker stop after counting is switched off?

Read the three words in [the cancellation fixture](../../tests/bench/cancellation.kf). Trace the String through the first iteration of `spin` and predict both stacks after `UNTIL` takes its back-edge. Predict the diagnostic when the sibling divides by zero. If you remove the loop's single cancellation poll, which word still owns the String while the parent waits? The exercise compiles both variants using a test-only compiler entry on Apple Silicon or GNU/Linux ARM64 or x86-64.

```sh
cargo test --locked --lib poll_only_worker_releases_owner_on_sibling_error
cargo test --locked --lib inline_child_restores_submission_on_return_and_unwind
python3 tests/bench/cancellation.py
```

[Check the worked answers](budget-policy-answers.md)
