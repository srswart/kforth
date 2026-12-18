---
advance:
  id: "ADV-RUNTIME-003"
  title: "Execute Forth comparisons, flags and bit operations"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "bindings", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T04:53:51.871724991+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

Make predicates and bit fields useful with the existing i32 stack and image vocabulary. See the [Phase 6B contract](../../../../docs/tech-direction/prototype-contract.md#phase-6b-integers-and-flags).

## Behavioral Change

Comparisons produce full-cell masks. Integer and borrowed-image inversion resolve by type. Invalid shifts fail at runtime.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-RUNTIME-003.
- [ ] Check signed, unsigned and zero comparisons and range limits.
- [ ] Add bit operations with explicit count handling.
- [ ] Show both uses of invert in one dictionary entry.

## Bug Fixes

None recorded.

## Risk + Rollback

A boolean encoded as 1 loses bits when used as a mask. An ambiguous name could allow an unchecked image write.

Remove the new numeric variants and restore the image-only dictionary description.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Exercise true and false outcomes, signed boundaries, borrowed resources and rejected shift counts.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- Which flag keeps all bits?
- What does an unsigned comparison see?
- What does invert consume?
- How can one recover from an invalid shift?
