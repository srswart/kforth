---
advance:
  id: "ADV-ARM64-014"
  title: "Evaluate artifact publication and runtime safety"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "hosts", "core", "runtime"]
  started_at: "2026-12-21T17:46:34.285768+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [security]
  work_products: [test_automation]
  status: planned
---

## Objective

Release evidence identifies the outcome of defensive checks at the linker, runtime ABI, resource cleanup and artifact publication boundaries.

Depends on [ADV-ARM64-013](ADV-ARM64-013.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Evaluation procedure

- [ ] Review checked-input validation, bounded resource operations, native handles, argument-vector tool invocation and cleanup paths. Record the scope, severity and disposition of findings.
- [ ] Run controlled failure tests for missing tools, mismatched archive, concurrent builds and interrupted links in temporary projects. Check that the published path identifies one complete artifact and contains no machine-specific private dependencies.

## Acceptance and evidence

Record artifact identities before and after failure, process status and output, runtime cleanup observations, and dependency/signature inspection. Force a failed rebuild following a successful build; require a diagnostic and no stale-success result. Record fixes and retest any release blocker.

## Risk and rollback

Withhold qualification for an unresolved publication, ownership or dependency failure. Retain the previous qualified compiler package.

## Check for Understanding

1. What protects two clients building the same target?
2. What must be observed after a linker failure?
3. Which check distinguishes a complete older executable from a successful new link?
4. How would you verify cleanup without relying only on exit status?
