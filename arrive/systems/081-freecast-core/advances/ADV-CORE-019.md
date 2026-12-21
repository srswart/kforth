---
advance:
  id: "ADV-CORE-019"
  title: "Select a named model profile during an explicit native solve"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core"]
  started_at: "2026-12-21T04:45:00.415053206+00:00"
  implementation_completed_at: 2026-12-21T04:46:47.682797+00:00
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 16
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

Select a named model profile during an explicit native solve. Depends on [ADV-CORE-017](ADV-CORE-017.md).

## Behavioral Change

Resolve an explicit name, then KFORTH_MODEL, only after the caller opts into model search. Retain flat settings and the four-field external trust pin.

## Planned Implementation Tasks

- [x] Confirm the work branch and review existing annotations.
- [x] Implement and exercise the public positive and negative controls.

## Risk + Rollback

Unreviewed settings could invalidate the comparison or disclose data. Use offline enumeration and retain the original pilot freeze.

## Evidence

The new named selection control initially returned CLI usage. All three native model tests passed after the parser and configuration changes.

[Worked exercise](../../../../docs/learning/model-profiles.md#140--which-profile-can-send-a-request).

## CI Evidence Notes

Local review unit `67bbf9d` scored 16 against its parent. The full extension scored 75 against `af1d8de`; the three implementation commits are independently reviewable. The combined workspace suite passed 393 Rust tests and 16 synthesis controls, strict Clippy, formatting and the browser Wasm build check. ARRIVE validated the plan and artifacts. This checkout has no ARRIVE rule lock for signed attestations.

## Changes Made

Added explicit profile selection, environment defaults, strict named configuration and legacy flat-file handling.

## Check for Understanding

1. With KFORTH_MODEL=local, which flags can send a proposal for an exhausted goal?
2. Which profile wins when the environment names local and the command names openai?
3. Why must changing only the endpoint invalidate a trusted selection?
4. What should bare --model do with a legacy flat file and no environment selection?
