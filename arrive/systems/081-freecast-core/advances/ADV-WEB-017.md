---
advance:
  id: "ADV-WEB-017"
  title: "Isolate compilation and exported calls in cancellable workers"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "backend"]
  started_at: "2026-12-19T13:08:22Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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
  status: in_progress
---

## Objective

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/repl-contract.md#execution-and-rollback) · Follows [ADV-WEB-015](ADV-WEB-015.md)

Bound interactive work even when a valid compiled program never returns.

## Behavioral Change

The page stays responsive during a build or invocation. Stop, timeout and reset discard that request and preserve the console.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Design a worker protocol with request identities, byte limits, cancellation and a parent watchdog. Test a valid nonterminating loop independently of the REPL budget.
- [ ] Compile and instantiate away from the UI thread. Give each run a fresh instance and copy results only after success. Terminate unresponsive workers and release stale buffers.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A stuck worker may retain memory or publish late output. Terminate on cancellation and disable compiled execution if isolation is unavailable.

## Evidence

- [ ] Stop an endless loop, interact with the console during the wait and run a short successful export afterward without reloading.
- [ ] Cancel during compilation, trap after a write and force a timeout. Verify no partial output or stale callback reaches a later request.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What should a paused console stack contain after an unrelated compiled invocation times out?
2. Where does the browser enforce elapsed time if the compiled module never calls back into JavaScript?
3. Why is ignoring a late promise insufficient to stop a tight loop?
4. How would the worker protocol change if a future mode allowed multiple calls on the same instance?
