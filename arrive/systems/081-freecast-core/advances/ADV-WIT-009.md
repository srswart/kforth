---
advance:
  id: "ADV-WIT-009"
  title: "Echo a bounded streaming POST body"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "hosts", "runtime", "backend"]
  started_at: "2026-12-21T12:18:13.891931+00:00"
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

Read multiple request chunks and write their exact bytes from kforth. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-008](ADV-WIT-008.md).

## Behavioral Change

On a real component HTTP host compare the POST body and response byte-for-byte for empty input, é, embedded zero and a multi-chunk binary body. Cover the declared bound and bound+1. Follow a failed request with a successful one and inspect resource counts in the fixture host.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Choose and document a body bound within kforth storage limits. Read until closed and distinguish a stream failure from normal completion. Chunk writes to the pinned WIT limit.
- [ ] Use the interpreter host to force short reads, an empty intermediate read and a failure. Release children on every exit and run successive requests on the same service.
- [ ] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Keep fixed GET available and gate body reading on the cleanup and size controls.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. Which observation distinguishes an empty chunk from end-of-stream?
2. What happens to a write larger than 4096 bytes in this binding?
3. Which resource must be released first after a read error?
4. How would a body-bound test catch a partial echo presented as success?
