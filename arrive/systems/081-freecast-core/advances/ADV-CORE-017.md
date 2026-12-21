---
advance:
  id: "ADV-CORE-017"
  title: "Constrain native model access and repair costs"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "synth"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T03:18:06Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: ["auth", "new_dependency", "public_api"]
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "The transport is a new native module with no prior behavior to reorganize."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-SYNTH-005](ADV-SYNTH-005.md).

Permit network search only in an explicitly authorized native solve with a trusted endpoint.

## Behavioral Change

Simulate a configured run with a local stub. Confirm enumeration precedes HTTP, an offline run sends nothing, a redirect cannot obtain credentials and cancellation leaves no changed lock.

## Implementation Tasks

- [x] Inspected `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failure before implementing the change.
- [x] Read `kforth.solve.toml` with an environment key name. Require endpoint trust outside the checkout, bound calls, tokens, bytes and time, redact logs and exercise up to eight model attempts.
- [x] Verified the worked trace, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Missing credentials inflated the request count. A JSON escape could conceal an echoed key. Count dispatch at the transport and inspect the decoded response too.

## Risk + Rollback

Untrusted configuration can disclose private source or credentials. Disable the transport and remove its configuration from active use.

## Evidence

- [x] `cargo test --test model` passed with loopback stubs. `cargo check --lib --target wasm32-wasip1` and the browser dependency check kept the transport native. The Linux kit built and six installer tests passed.
- [x] Verified [Lesson 136](../../../../docs/learning/phase-20d.md#136--when-does-a-solve-cost-a-request) and the [pilot evidence](../../../../docs/evaluations/phase-20d.md).
- [x] Checked the [CFUNote evidence](../../../evidence/ADV-CORE-017.json) and question links.

## CI Evidence Notes

Local validation passed strict Clippy, 391 workspace tests, 14 research controls and six installer tests. Live provider access was untested. The combined change scored 110 at `94c72d8` relative to `4de48b8`. Review the focused commits below separately. The shared gate, prompt boundary and replay protocol must agree across these changes. The [report](../../../../docs/evaluations/phase-20d.md) records the limitations.

## Changes Made

`5e09d31` and `b9bb2a5` introduce explicit opt-in and external trust. `e72aa9b`, `d38405c` and `0029d2a` cover actual dispatch, escaped echoes and cancellation. `802d307` includes distribution notices.

## Check for Understanding

1. On the sample goal, how many requests does an offline replay of `8 +` and `7 +` make?
2. Why must a change to the model ID alone invalidate the external trust pin?
3. Why did the missing-key test once report one request and where should `Client::send` count it?
4. If a second server returns a redirect after a failed proposal, what can reach the redirect target?
5. Which checks prevent a reply received after cancellation from replacing a valid lock?
