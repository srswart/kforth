---
advance:
  id: "ADV-BACKEND-021"
  title: "Charge straight-line paths while preserving the first failure"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.198266+00:00"
  implementation_completed_at: "2026-12-22T06:14:50.108936+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Compiled finite execution pays one common-path charge for a run of checked instructions and preserves its logical steps.

Depends on [ADV-RUNTIME-014](ADV-RUNTIME-014.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Charge straight-line scalar instructions

A shared charge plan gives each executed instruction weight one and batches consecutive total scalar operations. Effects, shifts, division, calls and control markers end a group. Rust preserves a unit fallback, direct native walks the original source sites on a failed reservation, and direct Wasm checks the group against the hosted remaining global. All group members before failure are unobservable scalar work.

## Acceptance and evidence

Rust, WASI and three direct CPUs distinguish exhaustion from division by zero at the same source operation. A scalar group exhausting at its fifth operation reports the fifth byte location on direct backends. Branches, empty arms, nested calls, WHILE and UNTIL have exact one-less cases. Browser steps(9999) and one-more(9999) retain opposite verdicts. [Qualification report and commands](../../../../docs/evaluations/command-budgets.md) · [Runnable lesson](../../../../docs/learning/budget-policy.md)

## Risk and rollback

An operation with a possible trap, resource release or visible effect requires a barrier unless a proof permits grouping. The interpreter and debugger retain individual instruction charges.

## Check for Understanding

1. Trace the stack after the second push in `1 0 / 99 +`. With two and three steps, what fails first?
2. Why does `charge_groups` in `src/backend/mod.rs` separate shifts from wrapping multiplication?
3. Walk a false IF and an empty true arm through the charge plan. Which join marker does each execute?
4. Which native slow-path source site must be reported for a five-scalar group given four steps? Could replaying a write preserve this contract?
5. Why does the second iteration of an UNTIL loop skip the BEGIN charge? Show the corresponding loop test in the public controls.
