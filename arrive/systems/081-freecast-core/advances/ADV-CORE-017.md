---
advance:
  id: "ADV-CORE-017"
  title: "Constrain native model access and repair costs"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "synth"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["auth", "new_dependency", "public_api"]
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

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-SYNTH-005](ADV-SYNTH-005.md).

Permit network search only in an explicitly authorized native solve with a trusted endpoint.

## Behavioral Change

Simulate a configured run with a local stub. Confirm enumeration precedes HTTP, an offline run sends nothing, a redirect cannot obtain credentials and cancellation leaves no changed lock.

## Planned Implementation Tasks

- [ ] Inspect `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Read `kforth.solve.toml` with an environment key name. Require endpoint trust outside the checkout, bound calls, tokens, bytes and time, redact logs and exercise up to eight model attempts.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Untrusted configuration can disclose private source or credentials. Disable the transport and remove its configuration from active use.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What happens if enumeration already found a passing body?
2. Where must trust be checked before reading an environment secret?
3. Why would redacting only the first request leave later attempts exposed?
4. How should a timeout consume the request budget without corrupting the prior lock?
