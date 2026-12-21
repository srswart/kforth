---
advance:
  id: "ADV-ARM64-011"
  title: "Preserve task and channel behavior on native workers"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "runtime", "hosts"]
  started_at: "2026-12-21T17:46:34.266326+00:00"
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

Typed task handles and capacity-one channels preserve order, ownership, cancellation and scoped cleanup, including when native workers overlap.

Depends on [ADV-ARM64-007](ADV-ARM64-007.md), [ADV-ARM64-008](ADV-ARM64-008.md), [ADV-ARM64-005](ADV-ARM64-005.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Reuse native scheduling and limit accounting. Transfer owned payloads across the assembly boundary through explicit runtime calls. Honor inline execution with zero worker permits.
- [ ] Exercise normal, failed and cancelled scopes, worker or channel limits and ordered effects. Verify actual thread overlap using a synchronized test control.

## Acceptance and evidence

Compare direct-tasks.kf (500), direct-channels.kf (221714) and task-failure.kf with native at zero and nonzero permits. Force the two completion orders and observe the same published order. Require evidence of distinct workers for the threaded claim.

## Risk and rollback

Retain the qualified inline path if threaded behavior fails and report that restriction. Preserve cleanup for abandoned work.

## Check for Understanding

1. What moves when an owned payload is sent?
2. Why can inline execution pass the numeric test?
3. How does the overlap control establish two workers?
4. Which effects must disappear after an unjoined worker fails?
