---
advance:
  id: "ADV-CHECKER-016"
  title: "Check which values and words can enter a task"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "bindings", "core", "hosts"]
  started_at: "2026-12-18T16:05:58.388074079+00:00"
  implementation_completed_at: 2026-12-19T02:38:19.417891277Z
  review_time_estimate_minutes: 60
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 31
  risk_flags: ["concurrency", "public_api"]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-CORE-010](ADV-CORE-010.md)

Use Phase 11 field types and Phase 12 name resolution to decide whether a worker can run in isolation.

## Behavioral Change

An integer or an owned string can move into a checked worker. A live borrow, a session cell and a record containing either are ineligible. A private helper that touches mutable module storage also makes its caller ineligible.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-016.
- [x] Specify transfer rules for input and output types. Inspect nested fields and concrete generic arguments separately from copy permission.
- [x] Walk resolved calls, including private helpers and every possible execution token target. Reject unknown effects and point to the first forbidden operation.
- [x] Show why a pure stack signature alone cannot certify a worker. Keep staging and worker permissions independent.

## Bug Fixes

None recorded.

## Risk + Rollback

Inspecting only the outer type or public signature could expose state. Reject unproven transfers and keep ordinary calls available.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Accept a worker that moves a record owning text. Reject moving it while a loan is live and reject a record that contains a cell.
- [x] Give two words identical effects. Make one call a private helper that reads a variable. Reject spawning it, including through a token choice.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` both tests in c07de0e failed on unknown spawn. `cargo test --test tasks` passed after tracing both stacks and the resolved worker graph. Separate test, checker and evidence commits for review.
- Lesson 49 covers the unsafe same-effect choice. The existing parser excludes cell fields. A nested buffer supplies a second negative control at the transfer boundary. Executor work follows in ADV-RUNTIME-007.

## Check for Understanding

1. Why can Pack containing a String move when dup fails?
2. What goes wrong if an effect representative substitutes for the quote target?
3. Follow State::add-x into the private helper and identify the first illegal operation.
4. How does the repeat edge add a target to a loop header?
5. What evidence would you require before allowing a crate binding in a worker?
