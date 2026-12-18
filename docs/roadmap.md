# kforth roadmap

The prototype implements the language through **Phase 8**. **Phase 9 is next**, starting with reusable descriptions of Rust bindings.

| Phase | Objective | Status |
| --- | --- | --- |
| 6A | Traditional word naming, comments and stack manipulation | Complete |
| 6B | Integer arithmetic, comparisons, flags and bitwise logic | Complete |
| 6C | Conditional execution with ownership checking | Complete |
| 6D | Structured loops and checked return-stack operations | Complete |
| 6E | Console output and a standard library written in kforth | Complete |
| 7 | Typed variables, constants, buffers and managed memory | Complete |
| 8 | Dictionary extension, execution tokens and compile-time programming | Complete |
| 9 | Expanded Rust crate integration | Next |

The [completed work for 6A through 6E](tech-direction/phase-6.md#completed-work) includes working examples and lessons. The [language contract](tech-direction/prototype-contract.md) describes what runs today. The [ARRIVE implementation plan](../arrive/implementation-plan.yaml) records the status and dependencies of each advance. Run `arrive plan show --status planned` to list the outstanding work.

## How to read the plan

Each link below opens an ARRIVE advance with an objective, acceptance checks and learning questions. Word spellings, example results and design choices for Phase 9 are proposals until their contracts and tests land. The next implementation step is [describing checked Rust bindings](../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-002.md).

For each new concept, add a worked trace, a counterexample and a runnable exercise to the [learning guide](learning/README.md). Keep [practice prompts](learning/practice.jsonl) separate from the [answers](learning/checks.md) and from any held-out model evaluation. Record qualifying experiments with [CFUNote](development.md#cfunote) as implementation proceeds.

Each phase ends with a program checked on native, WASI, compiled browser Wasm, the terminal REPL and the browser REPL. Use `python3 tests/hosts.py` and `python3 tests/browser.py` alongside the Rust tests. Check rejected inputs and the state left after failure as well as successful results.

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

**Console output and a standard library written in kforth.** Completed in v0.4.4. Run [the formatting example](../examples/format.kf) on all five paths and inspect [the library source](../src/checker/standard.kf) with `see spaces`. [Lessons 21–24](learning/phase-6e.md) cover exact text, failed output, the library and browser Wasm.

1. [ADV-REPL-004](../arrive/systems/081-freecast-core/advances/ADV-REPL-004.md) · Separate committed program output from REPL feedback
2. [ADV-BACKEND-004](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-004.md) · Carry program text across native, WASI and browser boundaries
3. [ADV-CORE-006](../arrive/systems/081-freecast-core/advances/ADV-CORE-006.md) · Load and teach a portable standard library written in kforth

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
3. [ADV-CORE-007](../arrive/systems/081-freecast-core/advances/ADV-CORE-007.md) · Evaluate bounded kforth expressions during compilation
4. [ADV-WEB-010](../arrive/systems/081-freecast-core/advances/ADV-WEB-010.md) · Explain generated words and verify token dispatch on every host

The [compile-time programming proposal](tech-direction/compile-time-programming.md) explores follow-up work outside the numbered phases.

## Phase 9

**Expanded Rust crate integration.** Bind one additional reviewed crate, explain its ownership effects and compare results with an independent reference on all five paths. A CRC-32 checksum is a candidate example. Crate selection and version review belong to implementation.

1. [ADV-BINDINGS-002](../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-002.md) · Describe checked Rust bindings independently of the image library
2. [ADV-CORE-008](../arrive/systems/081-freecast-core/advances/ADV-CORE-008.md) · Package approved crate dependencies for reproducible offline builds
3. [ADV-BINDINGS-003](../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-003.md) · Expose one additional portable Rust crate through a reviewed word
4. [ADV-HOSTS-004](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-004.md) · Verify Rust binding results and rejection cases across all five paths
