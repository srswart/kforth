# Phase 6 · A Forth vocabulary for kforth

The goal is a familiar JForth-style working vocabulary on the typed stack. Each change needs a stack effect, a failure case, an example on all five execution paths, and a short lesson. The [implementation plan](../../arrive/implementation-plan.yaml) tracks the advances.

| Phase | Scope | Implementation evidence |
| --- | --- | --- |
| 6A | Case-insensitive names, source comments and ownership-aware stack operations | [Contract](prototype-contract.md#phase-6a-names-and-comments) · [Stack program](../../examples/stack.kf) · [Lessons 5–8](../learning/phase-6a.md) |
| 6B | Integer arithmetic, comparisons, flags and bit operations | [Contract](prototype-contract.md#phase-6b-integers-and-flags) · [Arithmetic](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-007.md) · [Flags](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-003.md) · [Playground](../../arrive/systems/081-freecast-core/advances/ADV-WEB-006.md) · [Timer](../../examples/numbers.kf) · [Lessons 9–12](../learning/phase-6b.md) |

## Planning record

The initial Phase 6 plan in `2172701` recorded 6A. The 6B scope above was reconstructed from the vocabulary goal and the v0.4 stack contract. The order and labels of later phases are open. Record the agreed scope here when scheduling each phase, including any work explicitly deferred.

A future control-flow design will need to specify how branches agree on stack types and live loans. The present prototype still checks straight-line words with at most one declared output. A primitive may produce more than one intermediate value.
