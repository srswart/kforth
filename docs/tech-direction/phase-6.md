# Phase 6 · A Forth vocabulary for knotforth

The [knotforth roadmap](../roadmap.md) sets the sequence through Phase 9. Phase 6 brings a familiar JForth-style working vocabulary to the typed stack. Each change needs a stack effect, a failure case, an example on all five execution paths, and a short lesson. The [implementation plan](../../arrive/implementation-plan.yaml) tracks the advances.

## Completed work

| Phase | Scope | Implementation evidence |
| --- | --- | --- |
| 6A | Case-insensitive names, source comments and ownership-aware stack operations | [Contract](prototype-contract.md#phase-6a-names-and-comments) · [Syntax](../../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-002.md) · [Stack checks](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-006.md) · [Playground](../../arrive/systems/081-freecast-core/advances/ADV-WEB-005.md) · [Stack program](../../examples/stack.kf) · [Lessons 5–8](../learning/phase-6a.md) |
| 6B | Integer arithmetic, comparisons, flags and bit operations | [Contract](prototype-contract.md#phase-6b-integers-and-flags) · [Arithmetic](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-007.md) · [Flags](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-003.md) · [Playground](../../arrive/systems/081-freecast-core/advances/ADV-WEB-006.md) · [Timer](../../examples/numbers.kf) · [Lessons 9–12](../learning/phase-6b.md) |
| 6C | Nested conditionals, checked joins and selective execution | [Contract](prototype-contract.md#phase-6c-conditionals) · [Guarded division](../../examples/guard.kf) · [Lessons 13–16](../learning/phase-6c.md) |
| 6D | Structured loops, checked return stack and bounded interactive execution | [Return stack](prototype-contract.md#phase-6d-return-stack) · [Loops](prototype-contract.md#phase-6d-loops) · [Sum](../../examples/loops.kf) · [Lessons 17–20](../learning/phase-6d.md) |
| 6E | Committed output and a portable library | [Console](repl-contract.md#program-output) · [Hosts](prototype-contract.md#phase-6e-output) · [Formatting](../../examples/format.kf) · [Lessons 21–24](../learning/phase-6e.md) |

### 6C · Conditional execution with ownership checking

The [five advances](../roadmap.md#phase-6c) use one checked instruction stream. Both paths must agree on the types and height of the stack. They may supply different unborrowed owners. A live reference and its owner must have the same identities and positions at both exits. In the [branch fixture](../../tests/fixtures/branch.kf), `read-branch` borrows the chosen image after the join, while `borrowed` starts with an exclusive loan and consumes it in either arm.

### 6D · Structured loops and checked return-stack operations

The [four advances](../roadmap.md#phase-6d) add `>R`, `R>` and `R@`, with a return stack private to each word. Both stacks must recover their entry types when a loop repeats. An existing loan can survive unchanged. A new loan must end within the iteration. The [loop fixture](../../tests/fixtures/loops.kf) exercises both test orders, nesting, image swaps, string edits and the distinction between a test's exit state and the next iteration.

### 6E · Console output and a standard library written in knotforth

The [three advances](../roadmap.md#phase-6e) provide `EMIT`, `CR` and `.` through shared Rust formatting code. The [library](../../src/checker/standard.kf) implements `space` and `spaces` in knotforth. Both consoles discard tentative text on failure. The compiled browser module publishes output separately from each call's scalar result.

All five parts of Phase 6 are complete. [Phase 7](../roadmap.md#phase-7) begins with typed storage.
