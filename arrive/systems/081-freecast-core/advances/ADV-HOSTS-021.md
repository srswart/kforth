---
advance:
  id: "ADV-HOSTS-021"
  title: "Freeze model profiles and prepare comparative evaluation"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts"]
  started_at: "2026-12-21T04:45:00.424528833+00:00"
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
  facets: [quality]
  work_products: [test_automation]
  status: planned
---

## Objective

Freeze model profiles and prepare comparative evaluation. Depends on [ADV-SYNTH-008](ADV-SYNTH-008.md).

## Behavioral Change

Register model identities and bounded generation settings before sampling. Exercise a complete matched matrix with synthetic providers and keep exploratory model selection separate from the formal primary.

## Planned Implementation Tasks

- [x] Confirm the work branch and review existing annotations.
- [ ] Implement and exercise the public positive and negative controls.

## Automation Design and Oracle

Compare sealed requests, selected bodies and independent verdicts on replay.

## Test Data and Environment

Use public synthetic controls with an offline model stub.

## Control Validation

Reject a changed profile and an unapproved seal.

## Stability and Operations

Hold Phase 20E while the formal corpus and paid authorization are outstanding.

## Risk + Rollback

Unreviewed settings could invalidate the comparison or disclose data. Use offline enumeration and retain the original pilot freeze.

## Evidence

Pending implementation controls.

## Check for Understanding

1. Which inputs change the seal when a hosted output cap changes?
2. Why does replay need the profile of the original call?
3. How many calls can the three hosted conditions dispatch on 48 goals?
4. Which evidence is missing even when a dated model lookup returns HTTP 200?
