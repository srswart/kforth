---
advance:
  id: "ADV-SYNTH-008"
  title: "Discover provider capabilities and check compatibility"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth"]
  started_at: "2026-12-21T04:45:00.415053206+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 25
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

Discover provider capabilities and check compatibility. Depends on [ADV-CORE-019](ADV-CORE-019.md).

## Behavioral Change

Describe the selected wire contract and check model availability explicitly. Exercise the two body-only formats and compatible local or hosted gateways against the existing gate.

## Planned Implementation Tasks

- [x] Confirm the work branch and review existing annotations.
- [ ] Implement and exercise the public positive and negative controls.

## Risk + Rollback

Unreviewed settings could invalidate the comparison or disclose data. Use offline enumeration and retain the original pilot freeze.

## Evidence

Pending implementation controls.

## Check for Understanding

1. Which fields differ between Chat Completions and Messages for the same goal?
2. What does a model listing establish about a server that ignores an output limit?
3. Which external pin authorizes the metadata request?
4. When a provider returns prose or a truncated body, which part of kforth decides whether it can run?
