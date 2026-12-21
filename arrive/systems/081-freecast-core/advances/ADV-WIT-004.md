---
advance:
  id: "ADV-WIT-004"
  title: "Transfer bytes and text through host imports"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "checker", "runtime", "backend", "hosts"]
  started_at: "2026-12-21T12:18:13.859697+00:00"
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

Use the Stage 1 value types in the opposite direction across a host import. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-003](ADV-WIT-003.md).

## Behavioral Change

Call a byte-transforming host with non-ASCII bytes, an empty list and embedded zero. Compare exact outputs across interpreter and Wasm. A text echo must preserve é. Cover host failure, size rejection, repeated calls and reuse of a moved value.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Use a pinned WIT import and derive the core signature, including the caller-supplied return area. Track lowered arguments and lifted owners across success and failure.
- [ ] Teach the interpreter fixture host the same value-level contract and keep resource, pointer and loan types out of user declarations.
- [ ] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Retain integer imports and diagnose unsupported owned import signatures independently.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. Who supplies the result area for an indirect imported result?
2. Which bytes must survive a host call containing a zero byte?
3. Where is returned UTF-8 checked before creating an owner?
4. How do repeated calls expose reuse of old result storage?
