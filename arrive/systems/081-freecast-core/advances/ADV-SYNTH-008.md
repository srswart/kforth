---
advance:
  id: "ADV-SYNTH-008"
  title: "Discover provider capabilities and check compatibility"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth"]
  started_at: "2026-12-21T04:45:00.415053206+00:00"
  implementation_completed_at: 2026-12-21T04:50:23.315576+00:00
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 28
  risk_flags: []
  evidence: ["tdd:red-green", "tests:integration", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tdd:
      status: applied
    tidy_first:
      status: not_applicable
      rationale: "The existing selection and request boundaries were sufficient for the first failing control."
  status: complete
---

## Objective

Discover provider capabilities and check compatibility. Depends on [ADV-CORE-019](ADV-CORE-019.md).

## Behavioral Change

Describe the selected wire contract and check model availability explicitly. Exercise the two body-only formats and compatible local or hosted gateways against the existing gate.

## Planned Implementation Tasks

- [x] Confirm the work branch and review existing annotations.
- [x] Implement and exercise the public positive and negative controls.

## Risk + Rollback

Unreviewed settings could invalidate the comparison or disclose data. Use offline enumeration and retain the original pilot freeze.

## Evidence

The original CLI failed the new inspection control. All four native tests now pass, covering discovery, two loopback wire formats, bounded repair and redacted per-call usage. The configured OpenAI snapshot appeared in a live read-only listing.

[Worked exercise](../../../../docs/learning/model-profiles.md#141--does-a-listed-model-understand-the-request).

## CI Evidence Notes

Local review unit `cefaa76` scored 28 against its parent. The full extension scored 75 against `af1d8de`; the three implementation commits are independently reviewable. The combined workspace suite passed 393 Rust tests and 16 synthesis controls, strict Clippy, formatting and the browser Wasm build check. ARRIVE validated the plan and artifacts. This checkout has no ARRIVE rule lock for signed attestations.

## Changes Made

Added offline inspection, a separately pinned model listing and configurable bounded request fields. Recorded per-dispatch identity, generation settings, prompt digest, usage and estimated fees.

## Check for Understanding

1. Which fields differ between Chat Completions and Messages for the same goal?
2. What does a model listing establish about a server that ignores an output limit?
3. Which external pin authorizes the metadata request?
4. When a provider returns prose or a truncated body, which part of kforth decides whether it can run?
