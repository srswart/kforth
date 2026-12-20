---
advance:
  id: "ADV-WEB-018"
  title: "Run typed exports and download the current module"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "backend", "hosts"]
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

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6e-output) · Follows [ADV-WEB-016](ADV-WEB-016.md), [ADV-WEB-017](ADV-WEB-017.md)

Make compiled programs usable both in the playground and in a separate Wasm host.

## Behavioral Change

Choose a public word, supply signed integer arguments, inspect text and result separately, then save the exact validated module.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Derive argument controls from checked signatures. Validate arity and the full signed range before calling the worker. Distinguish zero, void and a trap.
- [ ] Decode output bytes with a fresh view. Bind the download to the successful revision, revoke replaced URLs and document a minimal external invocation.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Coercing a value in JavaScript can hide an invalid argument. Refuse malformed input and withdraw execution controls for stale builds.

## Evidence

- [ ] Run `calculate(3,4)` for 49 and `report()` for text plus 7. Save bytes, instantiate outside the playground and compare export results.
- [ ] Reject missing, fractional and out-of-range inputs. Check a void call, a zero result, a trap and a subsequent success without retained output.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. How do the argument order and result of `signed-pair` expose accidentally reversed inputs?
2. Which data in `web/engine.js` distinguishes a silent integer result from a void call?
3. Why must an output view be recreated after memory growth?
4. What independent test proves the saved module came from the edited source?
