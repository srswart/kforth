---
advance:
  id: "ADV-WEB-020"
  title: "Run tests and laws in the offline playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "runtime", "repl"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["concurrency", "public_api"]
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

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-CORE-014](ADV-CORE-014.md), [ADV-WEB-019](ADV-WEB-019.md).

Show test outcomes, contract locations and law counterexamples in the offline playground.

## Behavioral Change

Run a failing law offline, follow its span, copy the seed and reproduce its reduced tuple. Cancel a busy run and confirm the previous session remains usable.

## Planned Implementation Tasks

- [ ] Inspect `src/web/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Use isolated work in `web/` and discard results for obsolete editor revisions. Test keyboard navigation and narrow screens.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Late worker replies can describe a different file. Hide the run action and leave normal compilation available.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which values should remain on the prompt stack after a law run?
2. How does a worker attach the failing span to the right revision?
3. Why is clearing the panel alone insufficient on cancel?
4. How could a phone user reproduce a failure at the terminal?
