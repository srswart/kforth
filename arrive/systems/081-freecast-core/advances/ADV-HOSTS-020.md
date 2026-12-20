---
advance:
  id: "ADV-HOSTS-020"
  title: "Verify host reuse and device refusal before training"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "synth", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["auth", "caching"]
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [quality]
  work_products: [test_automation]
  status: planned
---

## Objective

[Phase 20E](../../../../docs/roadmap.md#phase-20e) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-e) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-CORE-018](ADV-CORE-018.md), [ADV-SYNTH-007](ADV-SYNTH-007.md).

**Conditional.** Start only after a recorded 20D go decision. On hold, defer this work.

Demonstrate host reuse, constrained receiver refusal and a clean handoff to Phase 21.

## Behavioral Change

Request a word twice and count one search and two full checks on a capable host. Verify a trusted delivery and explicit refusal of an altered or untrusted response on a constrained receiver.

## Planned Implementation Tasks

- [ ] Inspect `tests/hosts.py` and the relevant CFUNotes on the working branch.
- [ ] Prove the oracle detects the negative control before counting passing runs.
- [ ] Exercise a synthetic coordinator and receiver, verify offline replay, record limits and audit training exclusions. Keep models and credentials out of compiled artifacts.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Automation Design and Oracle

Count searches and gate runs independently of the response metadata. Verify against a pinned synthetic test identity.

## Test Data and Environment

Use synthetic controls in a clean workspace. Record fixture digests, tools and runner versions.

## Control Validation

A valid fixture succeeds. A wrong-context fixture fails despite having the same body.

## Stability and Operations

Repeat from clean state and compare ordered results. Preserve the input revision and first divergent observation for the host suite owner.

## Risk + Rollback

A simulated receiver may hide deployment assumptions. Limit support to tested environments and disable unverified delivery.

## Evidence

- [ ] Archive positive and negative control results, expected outcomes and repeat-run traces.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What should the second request save and what work must repeat?
2. Where should the harness count proposer calls separately from gate invocations?
3. Why would testing only a valid signature miss a receiver that accepts anything?
4. Which artifacts must be withheld when preparing the training handoff?
