# Worked answers for budget policy

The checker accepts the twelve-word Mandelbrot program. Its stack effects and worker argument types are valid. With zero worker permits the parent executes the two bands inline. Each child shares the submission's 100,000-step counter. At revision `913c024` the native and Apple Silicon direct commands both exited 101 with empty stdout. The direct command reported byte 1085 and instruction budget exhaustion. [Task program](../../bench/kf/mandelbrot-par.kf) · [Runtime budget](../../src/runtime/tasks.rs)

The scalar command builds successfully. Its runtime fault is division by zero. Replacing the divisor with 1 produces 100. Under the proposed three-step example, pushing 1 leaves two steps and stack `[1]`. Pushing 0 leaves one step and stack `[1, 0]`. The third charge succeeds and division traps. Neither 99 nor addition executes. With two steps the charge for division fails before the divisor is examined. Reserving five steps on entry would report exhaustion in both cases and lose the first diagnostic. An exact slow path can walk the original charge sites when a block reservation fails. [Arithmetic semantics](../../src/runtime/division.rs) · [Compiler review](../tech-direction/budgets-and-optimization-review.md)

### A successful reference can hide a failed build

Rust prints −10284706. The substitute kforth compiler exits 1 before producing an artifact. Exploration exits 0 after reporting both observations. Strict mode exits 1. Its JSON has a kforth build with `status: build_failed`, no kforth sample, and a Rust sample carrying the correct checksum. Counting the Rust answer as a kforth pass would allow a missing compiler to pass the gate.

### A busy child and a failed sibling

The checker knows `spin` takes ownership of a String. At runtime `>r` moves it to the return stack and `0` initializes the accumulator. After `1+ 0` the data stack is `[1, 0]`. `UNTIL` consumes the false flag, leaving `[1]` and the owned String on the return stack. Every trip around this loop passes one cancellation poll in the test build. No step is consumed by that poll.

The other worker divides 1 by zero. When its join fails, the parent drops the outstanding spinning job. The job signals cancellation and waits. The next poll lets the child unwind, releasing the String. The parent reports the division error and exits 101. Removing that single poll leaves the parent waiting until the test kills the command. The synchronized Rust test also witnesses the last strong owner disappear and proves a fresh submission can start and join another job. [Raw command observations](../evaluations/budget-controls.md)
