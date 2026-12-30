# Which instruction fails first?

With the current compiler, compare the two-task Mandelbrot program with a scalar expression. Predict where the task program fails with 100,000 steps, and what it prints with the command default. Predict the output of the scalar expression and the token responsible for failure.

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
  exe=$("$cli" build "$src" --target arm64-macos-direct --steps=100000) || exit 1
  KFORTH_WORKERS=0 "$exe"
  exe=$("$cli" build "$src" --target arm64-macos-direct) || exit 1
  KFORTH_WORKERS=0 "$exe"
  printf ': main ( -- i32 ) 1 0 / 99 + ;\n' > fault.kf
  for n in 2 3; do
    exe=$("$cli" build fault.kf --target arm64-macos-direct --steps="$n") || exit 1
    "$exe"
  done
  printf ': main ( -- i32 ) 1 1 / 99 + ;\n' > valid.kf
  exe=$("$cli" build valid.kf --target arm64-macos-direct) || exit 1
  "$exe"
)
```

Now take the checked body `1 0 / 99 +` on paper. Allow exactly three steps and charge one before each executed instruction. Predict the first fault. Change the allowance to two. Then try reserving all five steps before entering the body. Which predictions change? Compare your answers with the two compiled commands above. [Worked trace and observations](budget-policy-answers.md)

## Can a failed build pass the benchmark?

Predict the exit status for each invocation. Which implementation actually produced a checksum? The compiler override applies only to knotforth.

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


## Who can spend the last 4,095 steps?

A command has 100,001 steps and two worker permits. The parent spends one step from its first refill and starts a child. Imagine the child has used every step left in the shared pool. Predict what happens when the child asks for one more while its parent waits in `join`. Repeat the example with a limit of 100,000. The following controls hold a parent or sibling at a known point and measure unused credit after job exit.

```sh
cargo test --locked --lib parked_
cargo test --locked --lib finite_accounts_conserve_steps_in_both_completion_orders
cargo test --locked --lib inline_refill_cost_and_unlimited_shared_writes
```

[Worked answers](budget-policy-answers.md)
