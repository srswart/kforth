# kforth project brief

**Working name** kforth · **First version** v0.1 prototype · **Status** All three phases implemented and tested locally

Can a Forth programmer safely pass an owned resource through a sequence of words without naming variables or writing lifetimes? kforth tests that idea with a small language implemented in Rust. The same source runs in a native process, a browser and a WASI runtime.

## Who would use it?

A developer writing a calculation or text transformation for several hosts wants to define it once and call it from each host. Forth makes small operations easy to combine, but a stack-effect comment alone cannot prevent a word from duplicating a resource or dropping it during a borrow. kforth checks the stack effect at each call and reports mistakes at the source word.

The first users are the people building and evaluating the language. The prototype should help them decide whether the ownership rules are easy enough to explain from a stack trace.

## Two demonstrations

1. **Portability.** Compile one file containing `square` and `calculate`. Call `calculate(3, 4)` in a browser and execute the equivalent entry word natively and under WASI. All three must produce 49. The [host test](../tests/hosts.py) verifies this milestone.
2. **Ownership.** Build a string, pass it through a word that returns the owner, mutate it through an exclusive borrow and measure its length through a shared borrow. Only an integer crosses the host boundary. Reject a second program that tries to destroy the owner while borrowed. Show both the borrow and the offending operation in the diagnostic.

## What counts as success?

| Question | Evidence required for v0.1 |
| --- | --- |
| Can we read the program as Forth? | Both [example programs](tech-direction/prototype-contract.md) use postfix calls and checked signatures with no named locals or lifetime annotations. |
| Does the checker catch mistakes? | The negative examples fail before Cargo runs, with the file, location and reason. Valid programs compile as Rust without bypassing borrow checking. |
| Does it work on all three hosts? | A repeatable run records results for both programs on each host. A missing host or a wrong result fails the run. |
| Is there a path to Rust libraries? | The built-in string operations demonstrate how a declared stack effect maps to a reviewed Rust call. Document the remaining steps for a third-party crate. |

## Scope and decision after the trial

Limit v0.1 to one file, explicitly typed straight-line words, integer arithmetic, owned strings and short-lived borrows. Keep the compiler on the development machine. Defer control flow, type inference, general crate imports, a REPL, direct Wasm generation and compiling the compiler for the browser. ANS Forth compatibility and production safety certification are outside this experiment.

The [math program](../examples/math.kf) returned 49 and the [text program](../examples/text.kf) returned 4 on Linux, Chromium and Wasmtime. The text program needed two explicit borrows and one `swap`. The move through `greet` required no extra stack operations. The [invalid program](../tests/fixtures/loan-error.kf) also shows why releasing one of two references is insufficient.

The next design question is whether the final `swap drop` is natural for Forth programmers. Try the vocabulary on more examples before expanding the type system. A portable Rust crate behind a handwritten binding remains a separate experiment.

## Where to start

Try the [compiler and host tests](development.md) or read the [solution intent](solution-intent.md) for the design. The [ARRIVE implementation plan](../arrive/implementation-plan.yaml) tracks progress toward the two demonstrations. Freecast is the existing repository. Its identifiers remain stable until a separate rename.
