---
advance:
  id: "ADV-WIT-006"
  title: "Track imported resource owners, borrows and child lifetimes"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "checker", "runtime", "backend", "hosts"]
  started_at: "2026-12-21T12:18:13.872726+00:00"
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

Give a Wasm resource a distinct kforth type and consume or drop it exactly once. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-005](ADV-WIT-005.md).

## Behavioral Change

The interpreter and component host observe one drop per owned resource. Reject duplicate use, forged integers, wrong resource kind, borrow escape and closing a parent with a live child. Demonstrate that releasing the stream first permits finishing its body.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Model host identity and resource kinds in the checker, including consumed, borrowed and child resources. Lower owned transfers and resource-drop calls.
- [ ] Trace a mock host resource table in interpreter tests and instantiate the corresponding toy resource world in a component host. Define cleanup across rejected calls and traps.
- [ ] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Keep resource support limited to the selected interfaces until every ownership transition has a host trace.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. What remains after transferring an owned handle to the host?
2. Where is the relation between a stream and its parent body represented?
3. Why can two equal numeric handles belong to different types?
4. How should an early return clean up an unused owned stream?
