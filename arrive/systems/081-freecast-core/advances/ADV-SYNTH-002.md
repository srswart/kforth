---
advance:
  id: "ADV-SYNTH-002"
  title: "Reject candidates at the first failed gate"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth", "runtime", "backend", "checker"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: []
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-SYNTH-001](ADV-SYNTH-001.md).

Apply the seven ordered acceptance stages to every untrusted body, including locked and replayed ones.

## Behavioral Change

Inject one failure per stage. Reject a well-typed constant answer, a budget trap disguised as success and a divergent direct result. Report a known resource boundary as inconclusive.

## Implementation Tasks

- [x] Inspected `src/synth` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Partition examples deterministically before proposal. Instrument contracts throughout. Stop at the first failure and isolate each example and law. Compare integer order and trap classes across interpreter and direct Wasm.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A contract failure or a resource limit cannot satisfy an expected trap. A direct mismatch blocks acceptance.

## Risk + Rollback

A skipped stage can publish a false success. Disable acceptance and retain the failed stage trace for replay.

## Evidence

- [x] `cargo test --lib seven_stages` passed all injected failures. The host control exhausted direct fuel and preserved the previous lock.
- [x] Verified [Lesson 126](../../../../docs/learning/phase-20c.md#126--a-short-answer-can-be-wrong) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-SYNTH-002.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`568435d` exposed isolated observations. `0cc60f8` and `d506e5d` exercise and implement seven acceptance stages with seeded laws and fuel-bounded direct Wasm.

## Check for Understanding

1. Which expression does `max min` compute on `-3 0 10`?
2. At what stage does an underflow fail compared with a wrong output?
3. Why can a guarantee fail while a linked law is running in `src/synth/gate.rs`?
4. How do repeated checksums distinguish direct fuel exhaustion from a legitimate division trap?
5. How would you detect a backend reversing two observed integers?
