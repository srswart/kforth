---
advance:
  id: "ADV-ARM64-010"
  title: "Preserve contracts, law observations and failure locations"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "checker", "runtime", "hosts"]
  started_at: "2026-12-21T17:46:34.260138+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 45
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

Instrumented ARM commands enforce selected contracts and report reproducible law failures with their checked source locations.

Depends on [ADV-ARM64-005](ADV-ARM64-005.md), [ADV-ARM64-007](ADV-ARM64-007.md), [ADV-ARM64-008](ADV-ARM64-008.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Implement contract mode selection, call-site propagation and staged rollback on failed predicates. Keep erased-mode code consistent with ordinary native builds.
- [ ] Extend the seeded harness to instrumented contracts, retained pre-state and predicates over aggregates. Compare results across repeated batches and both contract modes.

## Acceptance and evidence

Use examples/contracts.kf and the contract/law cases in tests/hosts.py. Run the same seed twice; require the same failing tuple and source clause in a deliberate counterexample. Record the difference between a discarded assumption, a failed assertion and a crashed runner.

## Risk and rollback

Gate instrumented builds independently of ordinary commands; reject unsupported contract mode rather than silently erasing it.

## Check for Understanding

1. Where is the caller site captured across a helper call?
2. What happens to earlier output if a postcondition fails?
3. Which observation distinguishes a discard from a failure?
4. What information makes the counterexample replayable?
