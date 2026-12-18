# Phase 6 · A Forth vocabulary for kforth

The [kforth roadmap](../roadmap.md) sets the sequence through Phase 9. Phase 6 brings a familiar JForth-style working vocabulary to the typed stack. Each change needs a stack effect, a failure case, an example on all five execution paths, and a short lesson. The [implementation plan](../../arrive/implementation-plan.yaml) tracks the advances.

## Completed work

| Phase | Scope | Implementation evidence |
| --- | --- | --- |
| 6A | Case-insensitive names, source comments and ownership-aware stack operations | [Contract](prototype-contract.md#phase-6a-names-and-comments) · [Syntax](../../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-002.md) · [Stack checks](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-006.md) · [Playground](../../arrive/systems/081-freecast-core/advances/ADV-WEB-005.md) · [Stack program](../../examples/stack.kf) · [Lessons 5–8](../learning/phase-6a.md) |
| 6B | Integer arithmetic, comparisons, flags and bit operations | [Contract](prototype-contract.md#phase-6b-integers-and-flags) · [Arithmetic](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-007.md) · [Flags](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-003.md) · [Playground](../../arrive/systems/081-freecast-core/advances/ADV-WEB-006.md) · [Timer](../../examples/numbers.kf) · [Lessons 9–12](../learning/phase-6b.md) |

## Upcoming work

Each section links to planned advances. The questions guide design. The current prototype still checks straight-line words with at most one declared output. A primitive may produce more than one intermediate value.

### 6C · Conditional execution with ownership checking

[Planned advances for 6C](../roadmap.md#phase-6c)

When a flag selects one of two branches and the paths meet again, what can the checker prove about the remaining values? For example, if one path drops an image and the other keeps it, can the next word safely read it? If both paths leave an image, which loans are still live?

### 6D · Structured loops and checked return-stack operations

[Planned advances for 6D](../roadmap.md#phase-6d)

Which stack types and loans must agree when a loop repeats or exits? If a word moves an owner to the return stack, how will the checker track references to it on the data stack?

### 6E · Console output and a standard library written in kforth

[Planned advances for 6E](../roadmap.md#phase-6e)

Which output operations need host support, and which formatting words can be written in kforth? How should the terminal and browser handle output from a submission that later fails?
