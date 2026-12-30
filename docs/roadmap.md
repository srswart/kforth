# knotforth roadmap

**[Phase 20D](#phase-20d) has native model proposals and a completed local pilot.** [Read the results](evaluations/phase-20d.md) or try [Lessons 135–139](learning/phase-20d.md). The formal comparison awaits independent human review and hosted runs. [Phase 20E](#phase-20e) is on hold.

**[Phase 17](#phase-17) is complete.** Both playground builds passed the [offline compiler checks](evaluations/phase-17.md) on desktop and emulated touch viewports. [Try the compiler](development.md#try-the-browser-compiler) or work through [Lesson 87](learning/phase-17.md#87--can-a-working-download-be-wrong).

**[Phase 18](#phase-18) is complete.** Try the [collection algorithms](tech-direction/standard-library.md#collection-algorithms) in the terminal or the offline playground.

**[Phase 19](#phase-19) is complete.** Inspect a [source package](tech-direction/packages.md), lock it in the [CLI](tech-direction/packages.md#locked-projects-in-the-cli) and [reopen the bundle offline](tech-direction/repl-contract.md#locked-browser-projects).

**[Phase 20](#phase-20) is complete.** Follow an unsaved file through the [workspace example](../examples/workspace.rs) in [Lesson 98](learning/phase-20.md). Replay a repair through the [language server](tech-direction/language-server.md) in [Lesson 99](learning/phase-20.md#99--what-clears-an-editor-error). Navigate between imports and inspect ownership with [Lesson 100](learning/phase-20.md#100--which-word-did-i-call). Step through both stacks in [Lesson 101](learning/phase-20.md#101--where-did-the-4-go). Replay a source breakpoint in [Lesson 102](learning/phase-20.md#102--why-did-this-reference-expire). [Install the Zed extension](tech-direction/zed.md) and step through a loan in [Lesson 103](learning/phase-20.md#103--why-did-the-debugger-stay-on-line-5).

**[Phase 16](#phase-16) is complete.** Both Wasm routes pass the [portable host suite](evaluations/phase-16.md). The [matched comparison](evaluations/phase-16-performance.md) supports using direct emission for the [Phase 17 browser compiler](#phase-17). The CLI targets stay the same. Try [five experiments with the current CLI](learning/roadmap-16-20.md).

| Phase | Objective | Status |
| --- | --- | --- |
| 6A | Traditional word naming, comments and stack manipulation | Complete |
| 6B | Integer arithmetic, comparisons, flags and bitwise logic | Complete |
| 6C | Conditional execution with ownership checking | Complete |
| 6D | Structured loops and checked return-stack operations | Complete |
| 6E | Console output and a standard library written in knotforth | Complete |
| 7 | Typed variables, constants, buffers and managed memory | Complete |
| 8 | Dictionary extension, execution tokens and compile-time programming | Complete |
| 9 | Expanded Rust crate integration | Complete |
| 10 | Advanced compile-time programming | Complete |
| 11 | User-defined types and generic words | Complete |
| 12 | Modules, namespaces and reusable libraries | Complete |
| 12A | Safe concurrency | Complete |
| 13 | Browser interaction through DOM, events and graphics | Complete |
| 14 | Small language model evaluation using knotforth | Complete |
| 14A | Model size and structured knotforth teaching | Complete |
| 15 | Performance and direct Wasm generation experiments | Complete |
| 16 | Full direct Wasm backend | Complete |
| 17 | Interactive browser-based compiler | Complete |
| 18 | Expanded standard library and data structures | Complete |
| 19 | Package management and reusable libraries | Complete |
| 20 | Language server, debugger and editor integration | Complete |
| [20A](#phase-20a) | Named tests and isolated assertions | Complete |
| [20B](#phase-20b) | Contracts, invariants and reproducible laws | Complete |
| [20C](#phase-20c) | Goal words and offline synthesis | Complete |
| [20D](#phase-20d) | Model proposals and independent evaluation | Pilot complete, formal comparison pending |
| [20E](#phase-20e) | Host integration and trusted delivery | On hold |
| [21](#phase-21) | Small language model training and further evaluation | Future |

The [completed work for 6A through 6E](tech-direction/phase-6.md#completed-work) includes working examples and lessons. The [language contract](tech-direction/prototype-contract.md) describes what runs today. The [ARRIVE implementation plan](../arrive/implementation-plan.yaml) records the status and dependencies of each advance. Run `arrive plan show --status planned` to list the outstanding work.

## How to read the plan

Each link below opens an ARRIVE advance with an objective, acceptance checks and learning questions. The [learning guide](learning/README.md) links the lessons and exercises to these milestones.

For each new concept, add a worked trace, a counterexample and a runnable exercise to the [learning guide](learning/README.md). Keep [practice prompts](learning/practice.jsonl) separate from the [answers](learning/checks.md) and from any held-out model evaluation. Record qualifying experiments with [CFUNote](development.md#cfunote) as implementation proceeds.

The examples and acceptance checks for planned work are proposals. The dependency order preserves the roadmap sequence. It does not imply that every phase needs features from every earlier one.

For portable language changes, check a complete program on native, WASI, compiled browser Wasm, the terminal REPL and the browser REPL. Compare both browser compilers wherever direct emission is supported. The [Phase 16 inventory](evaluations/phase-16.md) checks every portable fixture on both routes. Use `python3 tests/hosts.py` and `python3 tests/browser.py` alongside the Rust tests. Check rejected inputs and the state left after failure as well as successful results. Test browser-specific behavior in the browser. For evaluation and performance work, record the inputs, environment and limitations alongside the results.

Three observations from v0.4.1 supply regression cases. Each CFUNote links to a question in its advance.

- **6C** · [Programs written before 6C could define words named IF, ELSE and THEN](../arrive/evidence/ADV-SYNTAX-003.json).
- **7** · [Moving an image into named storage will need to preserve the memory limit](../arrive/evidence/ADV-REPL-005.json).
- **9** · [A checksum can fit in a cell while its unsigned decimal spelling fails to parse](../arrive/evidence/ADV-HOSTS-004.json).

## Phase 6C

**Conditional execution with ownership checking.** Completed in v0.4.2. [Guarded division](../examples/guard.kf) skips a zero divisor. The checker rejects invalid moves on either path, even for a literal flag. See [lessons 13–16](learning/phase-6c.md).

1. [ADV-SYNTAX-003](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-003.md) · Parse nested conditionals and continue incomplete input
2. [ADV-CHECKER-008](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-008.md) · Check both arms and reconcile stack values and loans
3. [ADV-RUNTIME-004](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-004.md) · Interpret only the chosen branch and preserve session state
4. [ADV-BACKEND-003](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-003.md) · Lower checked branches to safe Rust on all compiler targets
5. [ADV-WEB-007](../arrive/systems/081-freecast-core/advances/ADV-WEB-007.md) · Demonstrate guarded division and branch diagnostics in the playground

## Phase 6D

**Structured loops and checked return-stack operations.** Completed in v0.4.3. [Sum the integers](../examples/loops.kf) using a saved accumulator. Both stacks must agree with loop entry when repeating. Live loans can cross an iteration if the references and their owners keep their identities and positions. See [lessons 17–20](learning/phase-6d.md).

1. [ADV-CHECKER-009](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-009.md) · Move typed values through a checked return stack
2. [ADV-SYNTAX-004](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-004.md) · Parse structured loops and check both stacks on every path
3. [ADV-RUNTIME-005](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-005.md) · Execute loops with bounded interactive work and consistent Rust lowering
4. [ADV-WEB-008](../arrive/systems/081-freecast-core/advances/ADV-WEB-008.md) · Teach loops with a countdown and a saved accumulator

## Phase 6E

**Console output and a standard library written in knotforth.** Completed in v0.4.4. Run [the formatting example](../examples/format.kf) on all five paths and inspect [the library source](../src/checker/standard.kf) with `see spaces`. [Lessons 21–24](learning/phase-6e.md) cover exact text, failed output, the library and browser Wasm.

1. [ADV-REPL-004](../arrive/systems/081-freecast-core/advances/ADV-REPL-004.md) · Separate committed program output from REPL feedback
2. [ADV-BACKEND-004](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-004.md) · Carry program text across native, WASI and browser boundaries
3. [ADV-CORE-006](../arrive/systems/081-freecast-core/advances/ADV-CORE-006.md) · Load and teach a portable standard library written in knotforth

## Phase 7

**Typed variables, constants, buffers and managed memory.** Completed in v0.5.0. The [storage example](../examples/storage.kf) fills a four-byte buffer with 1, 2, 3 and 4 and computes 10 on all five paths. Read the [storage contract](tech-direction/storage.md) and [lessons 25–28](learning/phase-7.md) for the loan trace, rollback checks and exercises.

1. [ADV-CHECKER-010](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-010.md) · Declare typed constants and mutable cells
2. [ADV-RUNTIME-006](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-006.md) · Add owned buffers with checked indexed reads and writes
3. [ADV-REPL-005](../arrive/systems/081-freecast-core/advances/ADV-REPL-005.md) · Preserve named state and reclaim managed storage on every exit
4. [ADV-WEB-009](../arrive/systems/081-freecast-core/advances/ADV-WEB-009.md) · Inspect typed storage and verify a portable buffer example

## Phase 8

**Dictionary extension, execution tokens and compile-time programming.** Completed in v0.6.0. The [dispatch example](../examples/dispatch.kf) captures 42 and 2 in two words and selects one with a runtime flag. All five paths return 43 and 3. See the [language contract](tech-direction/prototype-contract.md#phase-8-defining-words) and [lessons 29–32](learning/phase-8.md).

1. [ADV-SYNTAX-005](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-005.md) · Extend the dictionary with typed defining words
2. [ADV-CHECKER-011](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-011.md) · Check execution tokens against the stack effect of their targets
3. [ADV-CORE-007](../arrive/systems/081-freecast-core/advances/ADV-CORE-007.md) · Evaluate bounded knotforth expressions during compilation
4. [ADV-WEB-010](../arrive/systems/081-freecast-core/advances/ADV-WEB-010.md) · Explain generated words and verify token dispatch on every host

The [Phase 10 guide](tech-direction/compile-time-programming.md) extends this model to named values, checked code and compiler words.

## Phase 9

**Expanded Rust crate integration.** Completed in v0.7.0. The [checksum example](../examples/checksum.kf) borrows UTF-8 text for a CRC-32 calculation and reads the owner again. The [binding review](tech-direction/rust-bindings.md) covers package selection, lockfiles and work limits. [Lessons 33–36](learning/phase-9.md) reproduce the independent answers on all five paths.

1. [ADV-BINDINGS-002](../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-002.md) · Describe checked Rust bindings independently of the image library
2. [ADV-CORE-008](../arrive/systems/081-freecast-core/advances/ADV-CORE-008.md) · Package approved crate dependencies for reproducible offline builds
3. [ADV-BINDINGS-003](../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-003.md) · Expose one additional portable Rust crate through a reviewed word
4. [ADV-HOSTS-004](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-004.md) · Verify Rust binding results and rejection cases across all five paths

## Phase 10

**Advanced compile-time programming.** Completed in v0.8.0. The [portable program](../examples/metaprogramming.kf) combines a computed constant, named captures, a typed quotation and a compiler word. Input 1 gives 42 on all five paths. See [the language contract](tech-direction/prototype-contract.md#phase-10-compile-time-programming) and [lessons 37–40](learning/phase-10.md).

1. [ADV-SYNTAX-006](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-006.md) · Compute named constants with the isolated evaluator
2. [ADV-CHECKER-012](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-012.md) · Bind named integers to checked template slots
3. [ADV-CORE-009](../arrive/systems/081-freecast-core/advances/ADV-CORE-009.md) · Splice typed quotations through private helpers
4. [ADV-CHECKER-013](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-013.md) · Emit bounded instruction sequences from compiler words
5. [ADV-WEB-011](../arrive/systems/081-freecast-core/advances/ADV-WEB-011.md) · Teach and verify compile-time programming on five paths

## Phase 11

**User-defined types and generic words.** Completed in v0.9.0. [Point](../examples/records.kf) packs coordinates into one stack value. [Keep](../examples/generics.kf) accepts both an integer and a record owning a string. See [the language rules](tech-direction/prototype-contract.md#phase-11-records-and-generic-words) and [lessons 41–44](learning/phase-11.md).

1. [ADV-CHECKER-014](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-014.md) · Define named records and check ownership of their fields
2. [ADV-CHECKER-015](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-015.md) · Check generic words against concrete stack types

## Phase 12

**Modules, namespaces and reusable libraries.** Completed in v0.10.0. [Two modules](../examples/modules.kf) both define `scale`. The [shared library example](../examples/library) uses explicit files in the CLI and browser. See [lessons 45–48](learning/phase-12.md) and [the contract](tech-direction/prototype-contract.md#phase-12-modules-and-libraries).

1. [ADV-SYNTAX-007](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-007.md) · Resolve qualified names and enforce module visibility
2. [ADV-CORE-010](../arrive/systems/081-freecast-core/advances/ADV-CORE-010.md) · Load reusable libraries consistently across hosts

## Phase 12A

**Safe concurrency.** Completed in v0.11.0. The checker uses record layouts and resolved calls to verify worker inputs, outputs and access to state. Try the [two-task example](../examples/tasks.kf), [task rules and stack trace](tech-direction/safe-concurrency.md) and [lessons 49–54](learning/phase-12a.md).

1. [ADV-CHECKER-016](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-016.md) · Check which values and words can enter a task
2. [ADV-RUNTIME-007](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-007.md) · Give spawn and join scoped ownership rules
3. [ADV-BACKEND-006](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-006.md) · Run isolated tasks on bounded native Rust threads
4. [ADV-WEB-014](../arrive/systems/081-freecast-core/advances/ADV-WEB-014.md) · Run browser tasks in isolated Wasm Web Workers
5. [ADV-RUNTIME-008](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-008.md) · Move typed messages through bounded channels
6. [ADV-HOSTS-008](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-008.md) · Verify task lifetimes and recovery across hosts

## Phase 13

**Browser interaction through DOM, events and graphics.** Completed in v0.12.0. Try the [counter](../examples/counter.kf) and [moving marker](../examples/marker.kf) in the playground. Their checked handlers update the page after a successful submission. The [grid calculation](../examples/grid.kf) runs on all five paths. See [browser controls](tech-direction/browser-controls.md) and [lessons 55–58](learning/phase-13.md).

1. [ADV-WEB-012](../arrive/systems/081-freecast-core/advances/ADV-WEB-012.md) · Connect DOM controls and events to checked words
2. [ADV-WEB-013](../arrive/systems/081-freecast-core/advances/ADV-WEB-013.md) · Draw graphics from checked event data

## Phase 14

**Small language model evaluation using knotforth.** Completed using v0.12.0. The [report](evaluations/phase-14.md) compares first answers, unaided reviews and checker feedback. Try the [public scoring controls](../tests/evaluation/README.md) and [lessons 59–62](learning/phase-14.md).

1. [ADV-HOSTS-005](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-005.md) · Verify a scoring harness against known knotforth answers
2. [ADV-HOSTS-006](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-006.md) · Evaluate a small model on held-out knotforth tasks

## Phase 14A

Completed on 32 new tasks. The [matched comparison](evaluations/phase-14a.md) shows gains and losses for two sizes of Qwen3 with and without the [worked examples](../tests/evaluation/primer.json). Try [lessons 63–66](learning/phase-14a.md).

1. [ADV-HOSTS-009](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-009.md) · Verify matched comparisons of model size and teaching material
2. [ADV-HOSTS-010](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-010.md) · Compare Qwen3 sizes with and without worked knotforth lessons

## Phase 15

**Performance and direct Wasm generation experiments.** Completed. Try `--target wasm-direct` with [math.kf](../examples/math.kf). The [comparison](evaluations/phase-15.md) found smaller modules and faster builds on two examples. Repeated execution times overlapped. The Rust backend remains the default. See [lessons 67–70](learning/phase-15.md).

1. [ADV-HOSTS-007](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-007.md) · Establish a reproducible performance baseline
2. [ADV-BACKEND-005](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-005.md) · Experiment with direct Wasm emission from checked instructions

## Phase 16

**Full direct Wasm backend.** All twelve advances are complete. [Lessons 71–82](learning/phase-16.md) trace branches, loops, stack depth, token dispatch, output, storage, strings, records, bindings, tasks, channels, conformance and measurement. Direct emission covers the 59 portable programs in the [coverage report](evaluations/phase-16.md). The [target decision](evaluations/phase-16-performance.md) keeps `wasm` on Rust and `wasm-direct` explicit. Native executables, WASI entry points and interactive UI controls have separate hosts. [Learning exercise](learning/roadmap-16-20.md#direct-wasm).

1. [ADV-BACKEND-007](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-007.md) · Lower checked conditionals to direct Wasm **(complete)**
2. [ADV-BACKEND-008](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-008.md) · Preserve both stacks across loops and nested calls **(complete)**
3. [ADV-BACKEND-009](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-009.md) · Link generated words, modules and typed execution tokens **(complete)**
4. [ADV-BACKEND-010](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-010.md) · Publish bounded UTF-8 output from direct exports **(complete)**
5. [ADV-BACKEND-011](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-011.md) · Implement per-instance cells, owned buffers and rollback **(complete)**
6. [ADV-BACKEND-012](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-012.md) · Lower owned strings and temporary loans **(complete)**
7. [ADV-BACKEND-013](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-013.md) · Represent records and ownership-aware specializations **(complete)**
8. [ADV-BINDINGS-004](../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-004.md) · Supply portable implementations of reviewed crate bindings **(complete)**
9. [ADV-BACKEND-014](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-014.md) · Execute scoped tasks with a bounded Wasm scheduler **(complete)**
10. [ADV-BACKEND-015](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-015.md) · Transfer owned messages across bounded Wasm channels **(complete)**
11. [ADV-HOSTS-011](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-011.md) · Verify direct Wasm against the portable language contract **(complete)**
12. [ADV-HOSTS-012](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-012.md) · Measure the full backend and document the target decision **(complete)**

## Phase 17

**Interactive browser-based compiler.** Compile edited files and their libraries entirely in the browser. Run exports in isolation, inspect results and download a fresh module. Keep the existing interpreter available for interactive work. [Learning exercise](learning/roadmap-16-20.md#browser-compiler).

1. [ADV-WEB-015](../arrive/systems/081-freecast-core/advances/ADV-WEB-015.md) · Compile an in-memory project inside browser Wasm **(complete)** · [Lesson 83](learning/phase-17.md)
2. [ADV-WEB-016](../arrive/systems/081-freecast-core/advances/ADV-WEB-016.md) · Connect editor revisions to compile diagnostics **(complete)** · [Lesson 84](learning/phase-17.md#84--which-edit-produced-this-module)
3. [ADV-WEB-017](../arrive/systems/081-freecast-core/advances/ADV-WEB-017.md) · Isolate compilation and exported calls in cancellable workers **(complete)** · [Lesson 85](learning/phase-17.md#85--who-can-stop-a-loop)
4. [ADV-WEB-018](../arrive/systems/081-freecast-core/advances/ADV-WEB-018.md) · Run typed exports and download the current module **(complete)** · [Lesson 86](learning/phase-17.md#86--which-program-did-you-download)
5. [ADV-HOSTS-013](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-013.md) · Exercise the browser compiler offline and on narrow screens **(complete)** · [Lesson 87](learning/phase-17.md#87--can-a-working-download-be-wrong)

## Phase 18

**Expanded standard library and data structures.** Ship reusable knotforth words and ownership-aware collections. Test values, bounds, moves and recovery through the interpreter and both compilers. [Learning exercise](learning/roadmap-16-20.md#standard-library).

1. [ADV-STDLIB-001](../arrive/systems/081-freecast-core/advances/ADV-STDLIB-001.md) · Establish opt-in standard modules and numeric helpers **(complete)** · [Lesson 88](learning/phase-18.md#88--can-a-stack-mistake-give-the-right-answer)
2. [ADV-STDLIB-002](../arrive/systems/081-freecast-core/advances/ADV-STDLIB-002.md) · Add UTF-8 text and checked byte-buffer helpers **(complete)** · [Lesson 89](learning/phase-18.md#89--when-is-one-byte-too-few)
3. [ADV-STDLIB-003](../arrive/systems/081-freecast-core/advances/ADV-STDLIB-003.md) · Introduce bounded typed sequences with move semantics **(complete)** · [Lesson 90](learning/phase-18.md#90--who-owns-the-last-label)
4. [ADV-STDLIB-004](../arrive/systems/081-freecast-core/advances/ADV-STDLIB-004.md) · Provide deterministic string-keyed maps **(complete)** · [Lesson 91](learning/phase-18.md#91--is-zero-a-missing-key)
5. [ADV-STDLIB-005](../arrive/systems/081-freecast-core/advances/ADV-STDLIB-005.md) · Publish collection algorithms and cross-host examples **(complete)** · [Lesson 92](learning/phase-18.md#92--what-can-the-callback-see)

## Phase 19

**Package management and reusable libraries.** Declare and resolve versioned knotforth source packages. Lock repeatable builds, share a library between projects and reopen the same dependency set offline in the playground. [Learning exercise](learning/roadmap-16-20.md#packages).

1. [ADV-PACKAGES-001](../arrive/systems/081-freecast-core/advances/ADV-PACKAGES-001.md) · Define source package manifests and module ownership **(complete)** · [Lesson 93](learning/phase-19.md)
2. [ADV-PACKAGES-002](../arrive/systems/081-freecast-core/advances/ADV-PACKAGES-002.md) · Resolve shared dependencies and lock exact sources **(complete)** · [Lesson 94](learning/phase-19.md#94--can-the-right-answer-hide-a-stale-lock)
3. [ADV-PACKAGES-003](../arrive/systems/081-freecast-core/advances/ADV-PACKAGES-003.md) · Bundle and verify portable offline dependencies **(complete)** · [Lesson 95](learning/phase-19.md#95--what-travels-with-a-locked-project)
4. [ADV-CORE-012](../arrive/systems/081-freecast-core/advances/ADV-CORE-012.md) · Integrate locked projects into the CLI and terminal **(complete)** · [Lesson 96](learning/phase-19.md#96--which-project-changed)
5. [ADV-WEB-019](../arrive/systems/081-freecast-core/advances/ADV-WEB-019.md) · Reopen locked libraries in the offline playground **(complete)** · [Lesson 97](learning/phase-19.md#97--what-survives-a-failed-open)

## Phase 20

**Language server, debugger and editor integration.** Use the compiler for live diagnostics and navigation. Step through checked words, inspect both stacks and loans, and connect an editor to those services. [Learning exercise](learning/roadmap-16-20.md#editor-tools).

1. [ADV-TOOLING-001](../arrive/systems/081-freecast-core/advances/ADV-TOOLING-001.md) · Map checked workspace revisions back to source files · Complete
2. [ADV-TOOLING-002](../arrive/systems/081-freecast-core/advances/ADV-TOOLING-002.md) · Publish live compiler diagnostics over the Language Server Protocol · Complete
3. [ADV-TOOLING-003](../arrive/systems/081-freecast-core/advances/ADV-TOOLING-003.md) · Expose stack effects, visible completions and definitions · Complete
4. [ADV-RUNTIME-009](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-009.md) · Step through checked words and inspect both stacks · Complete
5. [ADV-TOOLING-004](../arrive/systems/081-freecast-core/advances/ADV-TOOLING-004.md) · Support source breakpoints through the Debug Adapter Protocol · Complete
6. [ADV-TOOLING-005](../arrive/systems/081-freecast-core/advances/ADV-TOOLING-005.md) · Ship and verify a first editor integration · Complete in Zed

## Phase 20A

**Named tests and isolated assertions.** The [sample suite](../examples/assertions.kf) passes on all five runner choices. Even passing assertions leave the session intact. [Conformance report](evaluations/phase-20a.md).

1. [ADV-SYNTAX-008](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-008.md) · Parse named tests and balanced assertions · Complete · [Lesson 104](learning/phase-20a.md#104--which-arrow-divides-the-assertion)
2. [ADV-CHECKER-017](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-017.md) · Check assertion stacks in independent frames · Complete · [Lesson 105](learning/phase-20a.md#105--can-a-test-borrow-the-prompt-stack)
3. [ADV-RUNTIME-010](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-010.md) · Run assertions without committing state · Complete · [Lesson 106](learning/phase-20a.md#106--should-a-passing-write-survive)
4. [ADV-BACKEND-016](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-016.md) · Emit isolated test entry points through Rust · Complete · [Lesson 107](learning/phase-20a.md#107--can-execution-continue-after-a-trap)
5. [ADV-BACKEND-017](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-017.md) · Emit direct Wasm assertion probes · Complete · [Lesson 108](learning/phase-20a.md#108--can-a-single-result-hide-a-swap)
6. [ADV-CORE-013](../arrive/systems/081-freecast-core/advances/ADV-CORE-013.md) · Run one test file on five targets · Complete · [Lesson 109](learning/phase-20a.md#109--which-command-actually-tests-the-answer)
7. [ADV-HOSTS-014](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-014.md) · Verify assertion failures and recovery across hosts · Complete · [Lesson 110](learning/phase-20a.md#110--can-five-runners-all-be-wrong)

## Phase 20B

**Contracts, invariants and reproducible laws.** The checker enforces purity and ownership. The [five-runner report](evaluations/phase-20b.md) records the same reduced counterexamples, explicit editor diagnostics and rollback controls. [Experiment B](learning/roadmap-20a-20e.md#experiment-b).

1. [ADV-SYNTAX-009](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-009.md) · Parse named effects, contract clauses and laws · Complete · [Lesson 111](learning/phase-20b.md#111--when-does-a-name-become-a-slot)
2. [ADV-CHECKER-018](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-018.md) · Resolve specification slots without changing word bodies · Complete · [Lesson 112](learning/phase-20b.md#112--can-a-loan-survive-a-move)
3. [ADV-CHECKER-019](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-019.md) · Check clause purity through calls and token flow · Complete · [Lesson 113](learning/phase-20b.md#113--can-a-token-hide-output)
4. [ADV-RUNTIME-011](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-011.md) · Enforce entry and exit contracts in the interpreter · Complete · [Lesson 114](learning/phase-20b.md#114--what-happens-to-a-failed-write)
5. [ADV-BACKEND-018](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-018.md) · Lower contract traps through Rust · Complete · [Lesson 115](learning/phase-20b.md#115--why-save-an-integer-before-a-loop)
6. [ADV-BACKEND-019](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-019.md) · Preserve contract checks and rollback in direct Wasm · Complete · [Lesson 116](learning/phase-20b.md#116--when-can-a-wasm-export-commit)
7. [ADV-RUNTIME-012](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-012.md) · Generate, replay and shrink law cases · Complete · [Lesson 117](learning/phase-20b.md#117--what-makes-a-counterexample-smaller)
8. [ADV-CORE-014](../arrive/systems/081-freecast-core/advances/ADV-CORE-014.md) · Expose contract modes and seeded law runs · Complete · [Lesson 118](learning/phase-20b.md#118--when-is-a-green-run-misleading)
9. [ADV-WEB-020](../arrive/systems/081-freecast-core/advances/ADV-WEB-020.md) · Run tests and laws in the offline playground · Complete · [Lesson 119](learning/phase-20b.md#119--which-revision-owns-a-result)
10. [ADV-TOOLING-006](../arrive/systems/081-freecast-core/advances/ADV-TOOLING-006.md) · Show specification diagnostics for the current Zed revision · Complete · [Lesson 120](learning/phase-20b.md#120--which-error-should-zed-show)
11. [ADV-HOSTS-015](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-015.md) · Verify contracts and law replay on all five paths · Complete · [Lesson 121](learning/phase-20b.md#121--what-can-five-runners-miss-together)

## Phase 20C

**Goal words and offline synthesis.** Enumerate or replay locally and recheck saved bodies in the declaration scope. The [verification report](evaluations/phase-20c.md) covers five runners, failure cases and browser controls. [Experiment C](learning/roadmap-20a-20e.md#experiment-c).

1. [ADV-SYNTAX-010](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-010.md) · Parse goal declarations and vocabulary restrictions · Complete · [Lesson 122](learning/phase-20c.md#122--where-is-the-body)
2. [ADV-CHECKER-020](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-020.md) · Resolve goals and confine candidate bodies · Complete · [Lesson 123](learning/phase-20c.md#123--can-a-helper-hide-a-side-effect)
3. [ADV-PACKAGES-004](../arrive/systems/081-freecast-core/advances/ADV-PACKAGES-004.md) · Share canonical lock handling without mixing trust · Complete · [Lesson 124](learning/phase-20c.md#124--which-lock-is-this)
4. [ADV-SYNTH-001](../arrive/systems/081-freecast-core/advances/ADV-SYNTH-001.md) · Identify specifications and encode solution locks · Complete · [Lesson 125](learning/phase-20c.md#125--what-makes-two-goals-the-same)
5. [ADV-SYNTH-002](../arrive/systems/081-freecast-core/advances/ADV-SYNTH-002.md) · Reject candidates at the first failed gate · Complete · [Lesson 126](learning/phase-20c.md#126--a-short-answer-can-be-wrong)
6. [ADV-SYNTH-003](../arrive/systems/081-freecast-core/advances/ADV-SYNTH-003.md) · Replay bounded proposals and redact repair messages · Complete · [Lesson 127](learning/phase-20c.md#127--what-can-the-next-attempt-learn)
7. [ADV-SYNTH-004](../arrive/systems/081-freecast-core/advances/ADV-SYNTH-004.md) · Enumerate short bodies by effect in a stable order · Complete · [Lesson 128](learning/phase-20c.md#128--two-stacks-in-a-breadth-first-search)
8. [ADV-CORE-015](../arrive/systems/081-freecast-core/advances/ADV-CORE-015.md) · Revalidate locked goals during offline project reads · Complete · [Lesson 129](learning/phase-20c.md#129--when-a-helper-changes)
9. [ADV-CORE-016](../arrive/systems/081-freecast-core/advances/ADV-CORE-016.md) · Solve selected goals offline and publish changes atomically · Complete · [Lesson 130](learning/phase-20c.md#130--publishing-one-answer)
10. [ADV-REPL-006](../arrive/systems/081-freecast-core/advances/ADV-REPL-006.md) · Inspect and solve goals transactionally in the terminal · Complete · [Lesson 131](learning/phase-20c.md#131--what-survives-a-failed-search)
11. [ADV-WEB-021](../arrive/systems/081-freecast-core/advances/ADV-WEB-021.md) · Enumerate goals locally in a cancellable browser worker · Complete · [Lesson 132](learning/phase-20c.md#132--which-browser-result-is-current)
12. [ADV-TOOLING-007](../arrive/systems/081-freecast-core/advances/ADV-TOOLING-007.md) · Navigate open goals and accepted body origins in Zed · Complete · [Lesson 133](learning/phase-20c.md#133--what-can-an-editor-promise)
13. [ADV-HOSTS-016](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-016.md) · Verify offline resolution, invalidation and isolation · Complete · [Lesson 134](learning/phase-20c.md#134--could-the-test-accept-a-fabricated-success)

## Phase 20D

**Model proposals and independent evaluation.** Opt in to model-backed repair only during explicit search. The [local pilot](evaluations/phase-20d.md) replayed 336/336 runs. The [formal comparison](tech-direction/synthesis-evaluation.md) needs fresh human-written oracles and the preregistered hosted model. [Experiment D](learning/roadmap-20a-20e.md#experiment-d).

1. [ADV-SYNTH-005](../arrive/systems/081-freecast-core/advances/ADV-SYNTH-005.md) · Adapt two model protocols to body-only proposals · Complete · [Lesson 135](learning/phase-20d.md#135--who-can-see-which-examples)
2. [ADV-CORE-017](../arrive/systems/081-freecast-core/advances/ADV-CORE-017.md) · Constrain native model access and repair costs · Complete · [Lesson 136](learning/phase-20d.md#136--when-does-a-solve-cost-a-request)
3. [ADV-HOSTS-017](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-017.md) · Freeze a private goal set and independent oracles · Awaiting human review · [Lesson 137](learning/phase-20d.md#137--design-an-oracle-before-seeing-an-answer)
4. [ADV-HOSTS-018](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-018.md) · Replay matched trials and detect false acceptances · Complete · [Lesson 138](learning/phase-20d.md#138--can-replay-repair-a-bad-score)
5. [ADV-HOSTS-019](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-019.md) · Measure synthesis quality and decide on host integration · Awaiting formal runs · [Lesson 139](learning/phase-20d.md#139--which-denominator-changes-the-decision)

### Phase 20D extension · Configurable model profiles

- [ADV-CORE-019](../arrive/systems/081-freecast-core/advances/ADV-CORE-019.md) · Select a named model profile during an explicit native solve.
- [ADV-SYNTH-008](../arrive/systems/081-freecast-core/advances/ADV-SYNTH-008.md) · Discover provider capabilities and check compatibility.
- [ADV-HOSTS-021](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-021.md) · Freeze model profiles and prepare comparative evaluation.

The three extension advances are implemented. The [model review](evaluations/phase-20d-model-review.md) summarizes the local pilot, public GPT-4.1 and GPT-5.5 results, spending and formal decision criteria. The formal primary remains `gpt-4.1-2025-04-14`. [OpenAI preparation record](evaluations/phase-20d-openai-preparation.md) · [Lessons 140–142](learning/model-profiles.md)

[ADV-CORE-020](../arrive/systems/081-freecast-core/advances/ADV-CORE-020.md) extends the native CLI with a runnable project starter, command-specific help and model-backed REPL goals. [Exercise](learning/terminal-projects.md)

## Phase 20E

**Host integration and trusted delivery.** **Conditional on a recorded 20D go decision.** Exchange checked bodies with a coordinator, revalidate cache hits and authenticate delivery to constrained devices. A hold defers this work. [Experiment E](learning/roadmap-20a-20e.md#experiment-e).

1. [ADV-SYNTH-006](../arrive/systems/081-freecast-core/advances/ADV-SYNTH-006.md) · Revalidate shared bodies by content identity
2. [ADV-CORE-018](../arrive/systems/081-freecast-core/advances/ADV-CORE-018.md) · Serve bounded JSON requests to a host coordinator
3. [ADV-SYNTH-007](../arrive/systems/081-freecast-core/advances/ADV-SYNTH-007.md) · Authenticate delivery to constrained devices
4. [ADV-HOSTS-020](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-020.md) · Verify host reuse and device refusal before training

## Phase 21

**Small language model training and further evaluation.** Keep this phase number and objective. Plan the training advances after 20D has reported and 20E has shipped or been explicitly deferred. Carry forward the evaluation method and aggregate findings. Exclude the private goals, oracles, proposals and repairs from training and public practice.

## Proposed Apple Silicon command target

The [direct ARM64 technical direction](tech-direction/arm64-macos-direct.md) describes how to reuse checked knotforth words to produce a macOS Mach-O executable. It includes a runnable ABI example. The [ARM64 component](../arrive/systems/081-freecast-core/components/arm64.yaml) owns the target-specific emitter, runtime ABI and acceptance fixtures. The independent `pass-arm64-macos-direct` in the [implementation plan](../arrive/implementation-plan.yaml) schedules four phases. The integer phase is implemented and verified on Apple Silicon. Run the [integer command exercise](learning/arm64-integer.md). The resource phase is implemented. The [scorer qualification](evaluations/arm64-resources.md) records the native body tests and exact-byte comparisons with both Wasm routes. The portable vocabulary phase is implemented. The [four-target qualification](evaluations/arm64-parity.md) includes worker overlap, rollback and a per-word execution matrix. The delivery phase qualified the offline kit and standalone commands on macOS 27.3. The direct target is opt-in. The [release decision and benchmarks](evaluations/arm64-delivery.md) record the open macOS 13 check.

| Phase | Advances in delivery order |
| --- | --- |
| Integer commands and Mach-O publication | [001 Mach-O leaf](../arrive/systems/081-freecast-core/advances/ADV-ARM64-001.md) · [002 Frames and staging](../arrive/systems/081-freecast-core/advances/ADV-ARM64-002.md) · [003 Integer/output gate](../arrive/systems/081-freecast-core/advances/ADV-ARM64-003.md) |
| Owned resources and the native scorer | [004 Owned resources](../arrive/systems/081-freecast-core/advances/ADV-ARM64-004.md) · [005 Compiled probes](../arrive/systems/081-freecast-core/advances/ADV-ARM64-005.md) · [006 Scorer gate](../arrive/systems/081-freecast-core/advances/ADV-ARM64-006.md) |
| Portable vocabulary and native behavior | [007 Records and collections](../arrive/systems/081-freecast-core/advances/ADV-ARM64-007.md) · [008 Token dispatch](../arrive/systems/081-freecast-core/advances/ADV-ARM64-008.md) · [009 Bindings](../arrive/systems/081-freecast-core/advances/ADV-ARM64-009.md) · [010 Contracts and laws](../arrive/systems/081-freecast-core/advances/ADV-ARM64-010.md) · [011 Tasks and channels](../arrive/systems/081-freecast-core/advances/ADV-ARM64-011.md) · [012 Portable-word gate](../arrive/systems/081-freecast-core/advances/ADV-ARM64-012.md) |
| Installation, release safety and performance | [013 Offline installation](../arrive/systems/081-freecast-core/advances/ADV-ARM64-013.md) · [014 Release safety](../arrive/systems/081-freecast-core/advances/ADV-ARM64-014.md) · [015 Performance and release decision](../arrive/systems/081-freecast-core/advances/ADV-ARM64-015.md) |

<a id="proposed-linux-native-direct-targets"></a>

## Linux native-direct targets

The [Linux technical direction](tech-direction/linux-native-direct.md) describes host-native, glibc-based ELF commands on AArch64 and x86-64. The [Linux component](../arrive/systems/081-freecast-core/components/linux.yaml) owns the target-specific delivery work. Both targets share the checked frontend and portable runtime. The [qualification report](evaluations/linux-native-direct.md) records the ARM64 opt-in decision and the outstanding native x86-64 hardware check.

| Phase | Planned advances in dependency order |
| --- | --- |
| Shared native ABI and ELF linking | [001 Preserve the checked native word interface across emitters](../arrive/systems/081-freecast-core/advances/ADV-LINUX-001.md) · [002 Build a host-matched runtime and stage Linux ELF links](../arrive/systems/081-freecast-core/advances/ADV-LINUX-002.md) · [003 Qualify the C and assembly boundary on both Linux architectures](../arrive/systems/081-freecast-core/advances/ADV-LINUX-003.md) |
| Integer commands on AArch64 and x86-64 | [004 Emit GNU/Linux AArch64 integer commands](../arrive/systems/081-freecast-core/advances/ADV-LINUX-004.md) · [005 Emit System V x86-64 integer commands](../arrive/systems/081-freecast-core/advances/ADV-LINUX-005.md) · [006 Qualify the public integer build and failure paths](../arrive/systems/081-freecast-core/advances/ADV-LINUX-006.md) |
| Owned values, concurrency and portable vocabulary | [007 Run owned resources and compiled probes on both Linux CPUs](../arrive/systems/081-freecast-core/advances/ADV-LINUX-007.md) · [008 Lower aggregates, execution tokens and bindings on Linux](../arrive/systems/081-freecast-core/advances/ADV-LINUX-008.md) · [009 Preserve contracts, laws and worker transfers on Linux](../arrive/systems/081-freecast-core/advances/ADV-LINUX-009.md) · [010 Replay the downstream bowling scorer on Linux](../arrive/systems/081-freecast-core/advances/ADV-LINUX-010.md) · [011 Audit the complete portable vocabulary on each Linux CPU](../arrive/systems/081-freecast-core/advances/ADV-LINUX-011.md) |
| Offline installation, release safety and performance | [012 Install matched offline GNU/Linux kits](../arrive/systems/081-freecast-core/advances/ADV-LINUX-012.md) · [013 Evaluate Linux artifact publication and runtime safety](../arrive/systems/081-freecast-core/advances/ADV-LINUX-013.md) · [014 Measure Linux performance and decide release per target](../arrive/systems/081-freecast-core/advances/ADV-LINUX-014.md) |

## Wasm component interfaces for HTTP applications

The [design review and runnable baseline](tech-direction/wasm-components.md) trace the [bowling service request](kforth-extension-prompt.md) through a separate compiler workstream. Stage 1 is approved and implemented. [Run the owned export exercise](learning/wasm-exports.md). The later advances are planned. The decimal library work can run independently.

| Milestone | Advances in delivery order |
| --- | --- |
| Agree the ABI and ship owned byte exports | [ADV-WIT-001](../arrive/systems/081-freecast-core/advances/ADV-WIT-001.md), [ADV-WIT-002](../arrive/systems/081-freecast-core/advances/ADV-WIT-002.md), [ADV-BACKEND-020](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-020.md) |
| Call a typed host and build a component | [ADV-WIT-003](../arrive/systems/081-freecast-core/advances/ADV-WIT-003.md), [ADV-WIT-004](../arrive/systems/081-freecast-core/advances/ADV-WIT-004.md), [ADV-WIT-005](../arrive/systems/081-freecast-core/advances/ADV-WIT-005.md) |
| Serve and echo requests with checked resources | [ADV-WIT-006](../arrive/systems/081-freecast-core/advances/ADV-WIT-006.md), [ADV-WIT-007](../arrive/systems/081-freecast-core/advances/ADV-WIT-007.md), [ADV-WIT-008](../arrive/systems/081-freecast-core/advances/ADV-WIT-008.md), [ADV-WIT-009](../arrive/systems/081-freecast-core/advances/ADV-WIT-009.md) |
| Convert decimal values in the portable library | [ADV-STDLIB-006](../arrive/systems/081-freecast-core/advances/ADV-STDLIB-006.md) |
| Qualify the downstream bowling service | [ADV-WIT-010](../arrive/systems/081-freecast-core/advances/ADV-WIT-010.md) |

## Application fixtures and the first developer cockpit

Signed decimal conversion, UTF-8 byte access and raw literals support a handwritten bowling fixture. The [metered byte-scan exercise](learning/byte-span.md) follows the bowling parser across both Wasm targets. The native terminal cockpit browses local projects and reviews checked word proposals. [Run the walkthrough](learning/cockpit.md) · [Executed cases and remaining questions](learning/cockpit-answers.md).

## Execution budgets and shared optimization

The [technical direction](tech-direction/budgets-and-optimization.md) supplies the workloads. The [review](tech-direction/budgets-and-optimization-review.md) records the current behavior, policy recommendations and performance gates. Start with the [budget exercise](learning/budget-policy.md).

**Benchmark and cancellation controls**

Completed. [Results, cancellation counterexample and reproduction commands](evaluations/budget-controls.md)

- [ADV-HOSTS-022 · Freeze the benchmark inputs and make failures visible](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-022.md)
- [ADV-RUNTIME-013 · Preserve worker cancellation independently of step charging](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-013.md)

**Command policy and bounded-host qualification**

Implemented. [Command behavior, bounded-host results and performance decisions](evaluations/command-budgets.md). Finite overhead exceeds the 1.30× goal on the measured targets.

- [ADV-RUNTIME-014 · Select budget policy at the command or host entry](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-014.md)
- [ADV-BACKEND-021 · Charge straight-line paths while preserving the first failure](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-021.md)
- [ADV-RUNTIME-015 · Account for worker-local step allowances across task exits](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-015.md)
- [ADV-HOSTS-023 · Qualify command budgets and native worker scaling](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-023.md)

**Shared transformations and intermediate performance gate**

Implemented at opt-in level one. [Per-target gate, exact charge controls and measured ratios](evaluations/shared-optimization.md) · [Worked exercise](learning/shared-optimization.md)

- [ADV-BACKEND-022 · Introduce an identity optimization level and differential validator](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-022.md)
- [ADV-BACKEND-023 · Fold safe integer constants and select native immediates](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-023.md)
- [ADV-BACKEND-024 · Remove scalar shuffles and unused total operations](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-024.md)
- [ADV-BACKEND-025 · Inline bounded words with depth and call-site provenance](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-025.md)
- [ADV-HOSTS-024 · Measure the shared transforms and immediates on each route](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-024.md)

**Native code generation and release decisions**

Implemented on all three native targets at level one. Level zero remains the default on every direct target. [Per-target decisions and measurements](evaluations/native-optimization.md) · [Native stack exercise](learning/native-optimization.md)

- [ADV-ARM64-016 · Allocate live scalar values on AArch64](../arrive/systems/081-freecast-core/advances/ADV-ARM64-016.md)
- [ADV-LINUX-015 · Allocate live scalar values under System V x86-64](../arrive/systems/081-freecast-core/advances/ADV-LINUX-015.md)
- [ADV-BACKEND-026 · Specialize direct calls and fuse single-use branches](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-026.md)
- [ADV-HOSTS-025 · Qualify optimizer defaults per target](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-025.md)

## Native loop performance follow-up

The [technical direction](tech-direction/native-loop-efficiency.md) records the measured gaps, candidate changes and release criteria. The four arithmetic and loop advances are complete. The three Buffer and release advances are planned. [Phase measurements](evaluations/native-loop-efficiency.md)

**Native arithmetic and loop transfers**

- [ADV-ARM64-017 · Lower proven power-of-two quotients on AArch64](../arrive/systems/081-freecast-core/advances/ADV-ARM64-017.md)
- [ADV-BACKEND-027 · Schedule scalar loop transfers without stack staging](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-027.md)
- [ADV-BACKEND-028 · Keep compatible loop values in the same register](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-028.md)
- [ADV-HOSTS-026 · Qualify arithmetic and loop improvements against the baseline](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-026.md)

**Native Buffer costs and release qualification**

- [ADV-HOSTS-027 · Isolate Buffer costs in the sieve workload](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-027.md)
- [ADV-RUNTIME-016 · Specialize the measured Buffer path or record deferral](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-016.md)
- [ADV-HOSTS-028 · Requalify native loop performance and per-target defaults](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-028.md)

## Browser learning notebook pilot

The [one-rack lesson](learning/bowling-notebook.md) runs locally or from a static site. [ADV-WEB-022](../arrive/systems/081-freecast-core/advances/ADV-WEB-022.md) records the pilot and its offline replay.

## Foundations learning path

The [Foundations course](learning/foundations.md) introduces the stack, factoring, decision tests and borrowing before the bowling lab. [ADV-WEB-023](../arrive/systems/081-freecast-core/advances/ADV-WEB-023.md) records its browser and offline controls.

## Named enum pilot

[ADV-CHECKER-021](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-021.md) introduces named alternatives and consuming, exhaustive matching. Try the [typed decimal result](learning/tagged-enums.md) in the fifth Foundations notebook. Generic result types and early error propagation are future language decisions.

## Typed options and map lookup

[ADV-CHECKER-022](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-022.md) introduces optional values, generic option signatures, and a shared map lookup. Follow a stored zero through [Maps::tally](learning/options.md).

## Guided AI development in the cockpit

[ADV-REPL-008](../arrive/systems/081-freecast-core/advances/ADV-REPL-008.md) connects a word plan, trusted-profile generation, review and a live project stack. Try the [guided terminal exercise](learning/cockpit.md#plan-and-implement-your-first-word).

[ADV-REPL-009](../arrive/systems/081-freecast-core/advances/ADV-REPL-009.md) adds [panel borders, resizing and independent scrolling](learning/cockpit.md#arrange-and-scroll-the-cockpit).
[ADV-REPL-010](../arrive/systems/081-freecast-core/advances/ADV-REPL-010.md) guides a learner through [planning and running a first word](learning/cockpit.md#plan-and-implement-your-first-word).
[ADV-REPL-011](../arrive/systems/081-freecast-core/advances/ADV-REPL-011.md) adds shared [CLI and cockpit model setup](learning/terminal-projects.md#set-up-project-models).
[ADV-REPL-012](../arrive/systems/081-freecast-core/advances/ADV-REPL-012.md) supports [switching trusted models in one session](learning/terminal-projects.md#trust-two-models-in-one-session).
