# Worked answers for budget policy

The checker accepts the twelve-word Mandelbrot program. Its stack effects and worker argument types are valid. With zero worker permits the parent executes the two bands inline. With `--steps=100000` the two children share the parent's finite allowance. With the command default the result is 96849353. At revision `913c024` the native and Apple Silicon direct commands both exited 101 with empty stdout. The direct command reported byte 1085 and instruction budget exhaustion. [Task program](../../bench/kf/mandelbrot-par.kf) · [Runtime budget](../../src/runtime/tasks.rs)

The scalar command builds successfully. Its runtime fault is division by zero. Replacing the divisor with 1 produces 100. With `--steps=3`, pushing 1 leaves two steps and stack `[1]`. Pushing 0 leaves one step and stack `[1, 0]`. The third charge succeeds and division traps. Neither 99 nor addition executes. With two steps the charge for division fails before the divisor is examined. Reserving five steps on entry would report exhaustion in both cases and lose the first diagnostic. The native-direct slow path walks the original charge sites when a block reservation fails. [Arithmetic semantics](../../src/runtime/division.rs) · [Compiler review](../tech-direction/budgets-and-optimization-review.md)

### A successful reference can hide a failed build

Rust prints −10284706. The substitute knotforth compiler exits 1 before producing an artifact. Exploration exits 0 after reporting both observations. Strict mode exits 1. Its JSON has a knotforth build with `status: build_failed`, no knotforth sample, and a Rust sample carrying the correct checksum. Counting the Rust answer as a knotforth pass would allow a missing compiler to pass the gate.

### A busy child and a failed sibling

The checker knows `spin` takes ownership of a String. At runtime `>r` moves it to the return stack and `0` initializes the accumulator. After `1+ 0` the data stack is `[1, 0]`. `UNTIL` consumes the false flag, leaving `[1]` and the owned String on the return stack. Every trip around this loop passes one cancellation poll in the unlimited command. No step is consumed by that poll.

The other worker divides 1 by zero. When its join fails, the parent drops the outstanding spinning job. The job signals cancellation and waits. The next poll lets the child unwind, releasing the String. The parent reports the division error and exits 101. Removing that single poll leaves the parent waiting until the test kills the command. The synchronized Rust test also witnesses the last strong owner disappear and proves a fresh submission can start and join another job. [Raw command observations](../evaluations/budget-controls.md)


### A parked parent

At 100,001 the parent can reserve 4,096 steps, spend one and hold 4,095. After the child consumes the unreserved 95,905 steps its next unit charge fails. A job never waits for a parent to return credit while that parent is joining it. At 100,000 each charge reserves exactly its weight, leaving 99,999 after the parent spends one. In the large-limit case, a running thread can have at most two *other* accounts holding up to 4,095 apiece. The maximum early failure at a unit charge is therefore 8,190 steps. An inline child shares its parent's account. Thread exit returns unused credit before another job can take its permit. The two parked-account test reaches that bound and spends the returned balance without overspending. [Account and cleanup tests](../../src/runtime/tasks.rs)
