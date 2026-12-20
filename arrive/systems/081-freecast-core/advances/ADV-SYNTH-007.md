---
advance:
  id: "ADV-SYNTH-007"
  title: "Authenticate delivery to constrained devices"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["auth", "new_dependency"]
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

[Phase 20E](../../../../docs/roadmap.md#phase-20e) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-e) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-SYNTH-006](ADV-SYNTH-006.md).

**Conditional.** Start only after a recorded 20D go decision. On hold, defer this work.

Define a reviewed delivery policy for a receiver unable to replay the full gate.

## Behavioral Change

Accept a known signed fixture with a trusted verifier. Reject altered source, wrong specification, stale policy, wrong target, expired or revoked credentials and an unknown signer.

## Planned Implementation Tasks

- [ ] Inspect `src/synth` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Use established library verification and external signing custody. Bind both digests and verification context to a versioned envelope. Document provisioning, key rotation and refusal when trust is unavailable.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A valid signature from the wrong context can authorize an unintended word. Disable non-verifying receivers until policy and trust are restored.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which digest changes if only the body changes?
2. Where does a receiver obtain its trusted identity independently of the envelope?
3. Why can an authentic answer still fail a human oracle?
4. How should a device respond when it cannot establish that a policy is current?
