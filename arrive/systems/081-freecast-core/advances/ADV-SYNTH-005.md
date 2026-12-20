---
advance:
  id: "ADV-SYNTH-005"
  title: "Adapt two model protocols to body-only proposals"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["new_dependency"]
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

Depends on [ADV-HOSTS-016](ADV-HOSTS-016.md).

Translate the common proposer request to OpenAI-compatible chat and Anthropic Messages formats.

## Behavioral Change

Use local fixtures for both formats. Accept one bounded body line and reject prose, multiple definitions, malformed or oversized responses. Send the same permitted information in each format.

## Planned Implementation Tasks

- [ ] Inspect `src/synth` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Build requests from the Phase 14A primer, intent, signature, visible vocabulary with effects and help, public examples, clauses, laws and safe repair. Feed all bodies through the shared gate.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A provider adapter may grant extra context or privileges. Disable that adapter and retain offline search.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which examples enter a request for a goal with six examples?
2. Where should the response lose its provider-specific framing?
3. How could an echoed prompt smuggle a definition into a candidate?
4. How would you prove a second provider sees the same permitted vocabulary?
