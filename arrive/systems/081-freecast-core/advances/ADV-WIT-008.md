---
advance:
  id: "ADV-WIT-008"
  title: "Serve a fixed response from an incoming-handler component"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "hosts", "backend", "runtime"]
  started_at: "2026-12-21T12:18:13.885680+00:00"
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

Serve GET / from kforth with the versioned incoming-handler interface. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-006](ADV-WIT-006.md), [ADV-WIT-007](ADV-WIT-007.md).

## Behavioral Change

Run the kforth-only component under wasmtime serve or wash dev. Assert GET / returns the agreed status, Content-Type and exact bytes. Reject setting a consumed outparam twice. A fixture with the output stream still live must fail its ownership check.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Generate bindings only for the pinned handler path. Construct fields and an outgoing response, transfer the outparam once, write a fixed body and finish it after releasing its child stream.
- [ ] Record host versions and the actual exported interface. Keep the kforth handler and deterministic interpreter host trace beside the real HTTP test.
- [ ] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Keep the component build usable for simple worlds while the HTTP adapter is gated on the host test.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. Which two owners arrive at handler entry?
2. Why does returning from the word not send the response?
3. Which step makes a second outparam.set invalid?
4. What must happen between the last write and outgoing-body.finish?
