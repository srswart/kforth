---
advance:
  id: "ADV-BACKEND-012"
  title: "Lower owned strings and temporary loans"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "runtime", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 95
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Follows [ADV-BACKEND-011](ADV-BACKEND-011.md)

Preserve UTF-8 bytes, moves, borrowing and resource limits in the direct compiler.

## Behavioral Change

Programs can move a string through a helper, append text, mutate under an exclusive loan and inspect the result.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Trace `examples/text.kf` from literal data through `greet` to the final release. Compare the checked owner and loan IDs with the integer local mapping.
- [ ] Emit bounded allocation, transfer, length, mutation and release operations. Reuse the checker's loan decisions and test repeated calls near capacity.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An obsolete handle might survive relocation. Keep managed string operations disabled if mutation or recovery corrupts another live value.

## Evidence

- [ ] Check `message_size() = 4` and a separate `"é" string & len nip` result of 2. Repeat across fresh instances and calls.
- [ ] Reject `tests/fixtures/loan-error.kf` before emission. Force capacity failure and verify the next small call succeeds.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What remains after `"Hi" string greet &mut "?" push & len`?
2. In `examples/text.kf` which word takes ownership and which operations only borrow?
3. Why would lowering every `String` copy as an ordinary integer duplicate be unsafe?
4. How would appending an emoji change the byte count and your boundary test?
