---
advance:
  id: "ADV-ARM64-010"
  title: "Preserve contracts, law observations and failure locations"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "checker", "runtime", "hosts"]
  started_at: "2026-12-21T17:46:34.260138+00:00"
  implementation_completed_at: "2026-12-21T18:42:03.777415+00:00"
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

Instrumented ARM commands enforce selected contracts and report reproducible law failures with their checked source locations.

Depends on [ADV-ARM64-005](ADV-ARM64-005.md), [ADV-ARM64-007](ADV-ARM64-007.md), [ADV-ARM64-008](ADV-ARM64-008.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

Contract builds retain pre-state in checked slots and report a failing clause plus its first caller. The probe protocol delivers those sites to the existing seeded assertion and shrinking harness.

## Planned implementation tasks

- [x] Implement contract mode selection, call-site propagation and staged rollback on failed predicates. Keep erased-mode code consistent with ordinary native builds.
- [x] Extend the seeded harness to instrumented contracts, retained pre-state and predicates over aggregates. Compare results across repeated batches and both contract modes.

## Acceptance and evidence

Seed 42 reproduced clause, caller, counterexample and discard counts. Default, erased and instrumented command builds passed. A persistent ARM store observed rollback after both precondition and postcondition failure. [Qualification and reproduction](../../../../docs/evaluations/arm64-parity.md) · [Exercise and worked answers](../../../../docs/learning/arm64-parity.md)

## Risk and rollback

Gate instrumented builds independently of ordinary commands; reject unsupported contract mode rather than silently erasing it.

## Check for Understanding

1. Trace the input retained by the [bounds contract](../../../../examples/contracts.kf). When must its old value be copied?
2. Follow a failed predicate from generated code through [the probe](../../../../src/backend/arm64_macos/probe.c). Where does its caller become a second source location?
3. Predict the letter and saved cell visible after a failed guarantee in [the export test](../../../../tests/arm64_macos/exports.py), then repeat with contracts erased.
4. At seed 42, how would the reports distinguish a reduced counterexample, a vacuous assumption and a missing runner record?
