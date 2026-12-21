---
advance:
  id: "ADV-ARM64-014"
  title: "Evaluate artifact publication and runtime safety"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "hosts", "core", "runtime"]
  started_at: "2026-12-21T17:46:34.285768+00:00"
  implementation_completed_at: "2026-12-21T19:00:58.643934+00:00"
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [security]
  work_products: [test_automation]
  status: complete
---

## Objective

Release evidence identifies the outcome of defensive checks at the linker, runtime ABI, resource cleanup and artifact publication boundaries.

Depends on [ADV-ARM64-013](ADV-ARM64-013.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Evaluation procedure

- [x] Review checked input, resource bounds, handle cleanup, external tool arguments and publication. Record the severity and disposition of each release finding.
- [x] Test a missing tool, an incompatible archive, a missing SDK, concurrent callers and a killed compiler with a surviving linker.

## Acceptance and evidence

The previous executable survived each failed link. The killed compiler's orphan produced 33 inside its own stage after another build published 22. The replacement's digest stayed constant. Eight concurrent callers published runnable, signature-verified commands with the expected contract behaviors. The runtime release counter and retained-state rollback controls passed. [Failure records](../../../evidence/arm64-delivery/publication.json) · [Safety review](../../../../docs/evaluations/arm64-delivery.md#release-safety-review)

## Risk and rollback

Withhold qualification for an unresolved publication, ownership or dependency failure. Retain the previous qualified compiler package.

## Check for Understanding

1. Walk through [the link driver](../../../../src/driver/build/arm64_macos.rs) after the compiler dies. Which process can still write, and which process performs the publication rename?
2. Predict the result and digest observed before killing the compiler, after the replacement build, and after the abandoned linker exits in [the interruption test](../../../../tests/arm64_macos/publication.py).
3. Why does observing a digest outside the two reference builds call for inspecting that snapshot? Which two contract outcomes are valid for this fixture?
4. A buffer moves from a slot and a read then fails. Where does [the runtime test](../../../../crates/kforth-arm64-runtime/src/lib.rs) observe its release count and the restored slot? What else would you inspect for a failed retained-state commit?
