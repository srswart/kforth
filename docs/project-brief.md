# knotforth project brief

**Name** knotforth (command `kforth`) · **Version** v0.12.0 prototype · **Status** Implemented and evaluated locally through Phase 15 · Phase 16 underway · Phases 17–20 planned

Can a Forth programmer safely pass an owned resource through a sequence of words without naming variables or writing lifetimes? knotforth tests that idea with a small language implemented in Rust. The same source runs in a native process, a browser and a WASI runtime.

## Who would use it?

A developer writing a calculation, text transformation or image filter for several hosts wants to define it once and call it from each host. Forth makes small operations easy to combine, but a stack-effect comment alone cannot prevent a word from duplicating a resource or dropping it during a borrow. knotforth checks the stack effect at each call and reports mistakes at the source word.

The first users are the people building and evaluating the language. The prototype should help them decide whether the ownership rules are easy enough to explain from a stack trace.

## Demonstrations

1. **Portability.** Compile one file containing `square` and `calculate`. Call `calculate(3, 4)` in a browser and execute the equivalent entry word natively and under WASI. All three must produce 49. The [host test](../tests/hosts.py) verifies this milestone.
2. **Ownership.** Build a string, pass it through a word that returns the owner, mutate it through an exclusive borrow and measure its length through a shared borrow. Only an integer crosses the host boundary. Reject a second program that tries to destroy the owner while borrowed. Show both the borrow and the offending operation in the diagnostic.
3. **Interaction.** Define a word in a [terminal or browser session](tech-direction/repl-contract.md), run it on existing stack values and recover from a rejected borrow without losing either the word or its data. Inspect the stack and dictionary as the program runs.
4. **Live images.** Choose **Examples → Image studio** and press **Run**. Use the console to filter the sample or a local PNG or JPEG. Verify the pixels with the same Rust operations as a compiled program.
5. **Events.** Choose **Examples → Moving marker** and press **Run**. Tap a cell and press **Next cell**. Compare the displayed count with the position of the marker.

## What counts as success?

| Question | Prototype evidence |
| --- | --- |
| Can we read the program as Forth? | The [examples](tech-direction/prototype-contract.md) use postfix calls and checked signatures with no named locals or lifetime annotations. |
| Does the checker catch mistakes? | The negative examples fail before Cargo runs, with the file, location and reason. Valid programs compile as Rust without bypassing borrow checking. |
| Does it work on all three hosts? | A repeatable run records results for every program on each host. A missing host or a wrong result fails the run. |
| Is there a path to Rust libraries? | Six image operations and a UTF-8 checksum use [reviewed Rust bindings](tech-direction/rust-bindings.md). The compiler supplies locked dependencies and checks each stack effect. |
| Can the REPL explain a failed input? | [Interactive tests](../tests/browser.py) compare error locations with the compiler and verify that a rejected submission preserves the session. |

## Scope and decision after the trial

The v0.1 compiler handles one file of explicitly typed straight-line words, integer arithmetic, owned strings and short-lived borrows. Phase 4 adds an interpreter and interactive sessions in v0.2. Type inference and general crate imports remain future work. Phase 15 introduced experimental direct Wasm emission. ANS Forth compatibility and production safety certification are outside this experiment.

The [math program](../examples/math.kf) returned 49 and the [text program](../examples/text.kf) returned 4 on Linux, Chromium and Wasmtime. The text program needed two explicit borrows and one `swap`. The move through `greet` required no extra stack operations. The [invalid program](../tests/fixtures/loan-error.kf) also shows why releasing one of two references is insufficient.

## Phase 5 results

The [v0.3 playground](tech-direction/image-resources.md) uses a handwritten binding to a small, portable Rust image library. The user starts with a sample or selects a local image, applies filters at the prompt and sees the result on a canvas. A rejected edit must preserve the image and the words already defined in the session.

The [image probe](../examples/image.kf) returned 178 on all five paths. Its filter pipeline uses one exclusive borrow inside `negative`. Reading the result takes one shared borrow and one swap to discard the owner. Tests covered rollback, repeated release and an offline 390 px touch layout. [Measurements and limits](tech-direction/image-resources.md#local-trial-results) cover desktop Chromium. Physical phone tests remain open.

## Phase 6A results

The [Forth vocabulary](tech-direction/prototype-contract.md#phase-6a-names-and-comments) adds case-insensitive lookup, punctuation in names, comments and ten stack words. The checker lets a program rearrange an owned image while preventing an accidental copy. The [stack example](../examples/stack.kf) returns 13726 on all five paths. [Four new lessons](learning/phase-6a.md) trace how these rules work through the parser, checker, interpreter and Rust generator.

## Phase 6B results

The [timer](../examples/numbers.kf) turns 125 seconds into 2 minutes, 5 seconds and an indicator at brightness 255. Its packed result is 205255 on all five execution paths. Division by zero and invalid shifts preserve an interactive session and trap in compiled Wasm. The [Phase 6 record](tech-direction/phase-6.md) tracks the vocabulary and [lessons 9–12](learning/phase-6b.md) trace the new calculations.

## Phase 6C results

The [guarded division program](../examples/guard.kf) returns 5 on all five execution paths. The checker examines both arms, including ownership and active loans, before the selected arm runs. The [lessons](learning/phase-6c.md) show how a diagnostic at `THEN` connects to an earlier borrow and how the Rust and Wasm paths handle skipped operations.

## Phase 6D results

The [sum example](../examples/loops.kf) counts down on the data stack and saves a running sum on the return stack. Inputs 0, 1 and 4 give 0, 1 and 10 on all five paths. The checker tracks ownership across both stacks. An endless loop exhausts the interactive budget and leaves the previous session intact. The [lessons](learning/phase-6d.md) follow a sum, an image loan and a pair of moving owners.

## Phase 6E results

The [formatting example](../examples/format.kf) prints two lines with different spacing and the number 7, then returns 7. All five execution paths agree on the bytes. The first [knotforth library](../src/checker/standard.kf) defines `space` and `spaces` using typed definitions, a checked loop and the primitive `emit`. [Lessons 21–24](learning/phase-6e.md) show how to inspect the source and test program text independently of the stack.

## Phase 7 results

[Typed storage](tech-direction/storage.md) adds integer constants, mutable cells and owned byte buffers. The [checksum program](../examples/storage.kf) returned 10 on all five paths. Independent probes also found 1 at index 0 and 4 at index 3. A failed write preserved the earlier cell and bytes. The playground shows a copy of up to 16 bytes per buffer. [Lessons 25–28](learning/phase-7.md) explore which errors the checker can catch and which depend on runtime state.

## Phase 8 results

The [dispatch example](../examples/dispatch.kf) defines an adder once and creates two words from it. A compile-time calculation supplies 42. A literal supplies 2. With input 1, the flag selects either 43 or 3 on all five paths. A choice between incompatible effects fails during checking. The dictionary shows the captured value and where it came from. [Lessons 29–32](learning/phase-8.md) separate the computation that creates a word from the call that uses it.

## Phase 9 results

The [checksum program](../examples/checksum.kf) calls the third-party Rust crate `crc` through a shared string borrow. The standard ASCII vector returned −873187034, empty text gave 0 and `é` gave 235179326. A second read of the original ASCII text returned 9. [Lessons 33–36](learning/phase-9.md) show how a separate Python reference catches a mistake shared by both engines.

## Phase 10 results

The [compile-time example](../examples/metaprogramming.kf) computes a constant, captures a named integer and a quotation, then inserts checked instructions through a compiler word. All five paths returned 42 for input 1. The [lessons](learning/phase-10.md) separate work at definition time from work at runtime.

## Phase 11 results

The [records program](../examples/records.kf) combined 3 and 7 into a point and returned 37. The [generic program](../examples/generics.kf) passed both 37 and an owned label through the same word. Reading the five bytes in “café” brought the total to 42. Both programs ran on all five paths. [Lessons 41–44](learning/phase-11.md) explain why a generic identity can move the label and a generic duplication fails.

## Phase 12 results

Two callers use [the same three library files](../examples/library). Both import Double and Triple. Their public words have the same local spelling. The [sum](../examples/library/combined.kf) returns 20 for input 4. The [difference](../examples/library/difference.kf) returns 4. Both libraries depend on the same Base module, which the loader checks once per project check. A failed import preserves the old interactive session. [Lessons 45–48](learning/phase-12.md) cover name resolution and recovery.

## Phase 12A results

The [tasks program](../examples/tasks.kf) computes two squares in isolated frames. Joining gives 500. Subtracting the results in input order gives −300 even if the second job finishes first. A capacity-one channel preserves the same order. Native execution supports two Rust workers. The playground can use isolated Wasm Web Workers. Synchronous Wasm exports and WASI execute cooperatively. [Lessons 49–54](learning/phase-12a.md) show how to check what a worker may do and recover from failures.

## Phase 13 results

The [browser controls](tech-direction/browser-controls.md) give checked words a button, a label and a canvas. A click can start a worker with an integer. Only the parent can change the page. A failed draw leaves the last label, marker and stored count intact. [Lessons 55–58](learning/phase-13.md) follow the event from the stack to the screen.

## Phase 14 results

On a private set of 48 tasks, Qwen3-0.6B correctly classified three valid programs. None of its 24 first code answers solved the assigned task. One repair passed after the checker identified an illegal copy. See the [trial report](evaluations/phase-14.md) for denominators, limitations and [lessons 59–62](learning/phase-14.md) for public examples.

## Phase 14A results

Both Qwen3 sizes solved 1/32 tasks with the short reference and 3/32 with eleven additional worked examples. On the 16 code tasks the larger model solved one with the reference and two with the lesson. See the [matched comparison](evaluations/phase-14a.md) for paired results and limitations. [Lessons 63–66](learning/phase-14a.md) explain how to check for hidden regressions.

## Phase 15 results

The [direct Wasm experiment](evaluations/phase-15.md) compiled two small integer programs to smaller modules. For `math.kf`, the median cold build fell from 135.58 ms with Rust to 2.79 ms with direct emission. Repeated-call timings overlapped on both programs. Rust remains the default. [Lessons 67–70](learning/phase-15.md) show how to interpret these results.

## Before Phase 21

[Phases 16–20](roadmap.md#phase-16) added direct Wasm coverage, the browser compiler, collections, locked packages and editor integration in Zed. The [five stages before model training](roadmap.md#phase-20a) ask whether a programmer can describe a word precisely enough to test a hand-written implementation and reject a plausible wrong answer from a search.

[Phase 20A](evaluations/phase-20a.md) adds executable examples and expected traps. Contracts and reproducible laws remain independent next steps. Then try bounded offline synthesis and measure how often an accepted body fails an independent human oracle. Make host delivery conditional on that result. [Five experiments](learning/roadmap-20a-20e.md) illustrate the risks with today’s compiler. Keep Phase 21 for small language model training and further evaluation.

## Where to start

Try the [compiler and host tests](development.md) or read the [solution intent](solution-intent.md) for the design. Try [guarded division](learning/phase-16.md) to see the first Phase 16 advance in action. The [ARRIVE implementation plan](../arrive/implementation-plan.yaml) tracks scheduled advances. Freecast is the existing repository. Its identifiers remain stable until a separate rename.
