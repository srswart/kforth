# kforth project brief

**Working name** kforth · **Version** v0.2 prototype · **Status** Phases 1–4 implemented and tested locally · Phase 5 planned

Can a Forth programmer safely pass an owned resource through a sequence of words without naming variables or writing lifetimes? kforth tests that idea with a small language implemented in Rust. The same source runs in a native process, a browser and a WASI runtime.

## Who would use it?

A developer writing a calculation or text transformation for several hosts wants to define it once and call it from each host. Forth makes small operations easy to combine, but a stack-effect comment alone cannot prevent a word from duplicating a resource or dropping it during a borrow. kforth checks the stack effect at each call and reports mistakes at the source word.

The first users are the people building and evaluating the language. The prototype should help them decide whether the ownership rules are easy enough to explain from a stack trace.

## Demonstrations

1. **Portability.** Compile one file containing `square` and `calculate`. Call `calculate(3, 4)` in a browser and execute the equivalent entry word natively and under WASI. All three must produce 49. The [host test](../tests/hosts.py) verifies this milestone.
2. **Ownership.** Build a string, pass it through a word that returns the owner, mutate it through an exclusive borrow and measure its length through a shared borrow. Only an integer crosses the host boundary. Reject a second program that tries to destroy the owner while borrowed. Show both the borrow and the offending operation in the diagnostic.
3. **Interaction.** Define a word in a [terminal or browser session](tech-direction/repl-contract.md), run it on existing stack values and recover from a rejected borrow without losing either the word or its data. Inspect the stack and dictionary as the program runs.

## What counts as success?

| Question | Prototype evidence |
| --- | --- |
| Can we read the program as Forth? | Both [example programs](tech-direction/prototype-contract.md) use postfix calls and checked signatures with no named locals or lifetime annotations. |
| Does the checker catch mistakes? | The negative examples fail before Cargo runs, with the file, location and reason. Valid programs compile as Rust without bypassing borrow checking. |
| Does it work on all three hosts? | A repeatable run records results for both programs on each host. A missing host or a wrong result fails the run. |
| Is there a path to Rust libraries? | The built-in string operations demonstrate how a declared stack effect maps to a reviewed Rust call. Document the remaining steps for a third-party crate. |
| Can the REPL explain a failed input? | [Interactive tests](../tests/browser.py) compare error locations with the compiler and verify that a rejected submission preserves the session. |

## Scope and decision after the trial

The v0.1 compiler handles one file of explicitly typed straight-line words, integer arithmetic, owned strings and short-lived borrows. Phase 4 adds an interpreter and interactive sessions in v0.2. Control flow, type inference, general crate imports and direct Wasm generation remain future work. ANS Forth compatibility and production safety certification are outside this experiment.

The [math program](../examples/math.kf) returned 49 and the [text program](../examples/text.kf) returned 4 on Linux, Chromium and Wasmtime. The text program needed two explicit borrows and one `swap`. The move through `greet` required no extra stack operations. The [invalid program](../tests/fixtures/loan-error.kf) also shows why releasing one of two references is insufficient.

## Next trial · Phase 5

The [v0.3 plan](tech-direction/image-resources.md) tests a handwritten binding to a small, portable Rust image library. The user starts with a sample or selects a local image, applies filters at the prompt and sees the result on a canvas. A rejected edit must preserve the image and the words already defined in the session.

The trial succeeds when the same filter produces the expected pixel value on all five execution paths, a phone-sized browser can run the interactive demonstration, and repeated edits release their resources. Review how many explicit borrows and stack shuffles the pipeline needs before extending the vocabulary.

## Where to start

Try the [compiler and host tests](development.md) or read the [solution intent](solution-intent.md) for the design. The [ARRIVE implementation plan](../arrive/implementation-plan.yaml) tracks completed and planned phases. Freecast is the existing repository. Its identifiers remain stable until a separate rename.
