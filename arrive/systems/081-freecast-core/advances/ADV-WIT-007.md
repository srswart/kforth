---
advance:
  id: "ADV-WIT-007"
  title: "Lower the WIT value shapes reached by incoming HTTP"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "checker", "backend", "runtime", "hosts"]
  started_at: "2026-12-21T12:18:13.879133+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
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

Implement the selected aggregate and scalar layouts needed for the HTTP calls in the design. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-005](ADV-WIT-005.md).

## Behavioral Change

Use a reference component host to round-trip None versus Some(empty), two headers with duplicate names and binary values, and success versus a payload-bearing error. Compare typed interpreter values, inspect the indirect result layout, and reject an unsupported world.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Derive the reachable WIT layouts for options, results, tagged payloads, nested lists/tuples, resource slots, status/code widths and u64 stream lengths. Include every case of error-code reached by a selected signature.
- [ ] Generate aligned return areas for the appropriate call direction and checked data accessors. Reject unsupported shapes during build with the WIT item named.
- [ ] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Restrict acceptance to the verified signatures if a broader type family cannot be round-tripped.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. Which bytes distinguish None from Some(empty)?
2. Where do discriminants and payload alignment affect an indirect result?
3. Which test reveals lost duplicate header names?
4. How can a bounded i32 count be passed as a WIT u64 without changing its value?
