---
advance:
  id: "ADV-SYNTH-005"
  title: "Adapt two model protocols to body-only proposals"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth", "syntax"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T03:18:06Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: ["new_dependency"]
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
      rationale: "The change adds request filtering and protocol behavior directly to the existing proposer boundary."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-HOSTS-016](ADV-HOSTS-016.md).

Translate the common proposer request to OpenAI-compatible chat and Anthropic Messages formats.

## Behavioral Change

Use local fixtures for both formats. Accept one bounded body line and reject prose, multiple definitions, malformed or oversized responses. Send the same permitted information in each format.

## Implementation Tasks

- [x] Inspected `src/synth` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failure before implementing the change.
- [x] Build requests from the Phase 14A primer, intent, signature, visible vocabulary with effects and help, public examples, clauses, laws and safe repair. Feed all bodies through the shared gate.
- [x] Verified the worked trace, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Raw spans could retain comments between visible tokens. Rendering the selected fields removes the comments before either adapter sees them.

## Risk + Rollback

A provider adapter may grant extra context or privileges. Disable that adapter and retain offline search.

## Evidence

- [x] `cargo test --lib protocols_share_only_public_fields` passed. Both envelopes use the same user data. The model integration suite also checks returned bodies and repairs.
- [x] Verified [Lesson 135](../../../../docs/learning/phase-20d.md#135--who-can-see-which-examples) and the [pilot evidence](../../../../docs/evaluations/phase-20d.md).
- [x] Checked the [CFUNote evidence](../../../evidence/ADV-SYNTH-005.json) and question links.

## CI Evidence Notes

Local validation passed strict Clippy, 391 workspace tests, 14 research controls and six installer tests. Live provider access was untested. The combined change scored 110 at `94c72d8` relative to `4de48b8`. Review the focused commits below separately. The shared gate, prompt boundary and replay protocol must agree across these changes. The [report](../../../../docs/evaluations/phase-20d.md) records the limitations.

## Changes Made

`dcd242a` and `cd75847` cover both formats. Serialize only public fields and a small primer. Treat the first accepted line as a candidate verified by the ordinary gate. Use a stage alone for withheld failures.

## Check for Understanding

1. For the three examples in lesson 135, which two values enter the request with seed 42?
2. Where does `Protocol::decode` reject a truncated reply before any kforth tokens run?
3. How could a private comment survive inside a public assertion if `Request::public` copied source ranges?
4. What can a second request reveal after the first body failed a withheld case?
5. How would you test that adding another protocol grants no access to helper definitions?
