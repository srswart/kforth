---
advance:
  id: "ADV-REPL-007"
  title: "Review checked words in a terminal cockpit"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "core", "synth", "packages", "tooling"]
  started_at: "2026-12-21T13:13:51.932224+00:00"
  implementation_completed_at: 2026-12-21T13:17:33.163452+00:00
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: ["concurrency"]
  evidence: ["tests:unit", "tests:integration", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Give the developer a local review station for a saved definition, pending goal and an uncommitted proposal.

## Behavioral Change

The keyboard interface groups qualified names, follows direct word calls and reverse edges, shows saved and proposed interpreter outcomes, and steps through pre-instruction snapshots. A typed or generated body has separate preview, trial and publication actions.

## Changes Made

The native driver owns terminal cleanup and asynchronous trusted requests. The review model pins the project and solution lock, replays existing solutions, checks a separate executable dictionary and clones it per case. Source edits use atomic publication and goal acceptance publishes the solution lock.

## Evidence

[Walkthrough](../../../../docs/learning/cockpit.md) · [Answers, commands and observed results](../../../../docs/learning/cockpit-answers.md)

## Risk + Rollback

The terminal frontend is native-only. Unresolved dependencies can prevent execution of the remaining dictionary. The review marks that condition and preserves declaration browsing. No human comprehension study has run.

The combined branch scored 120 against `5fc0e31`. Review the language and portable library in `672f775` first. In `3f9b69f`, review the verification and publication paths in `src/repl/cockpit.rs` alongside the headless tests, then the keyboard frontend alongside the pseudo-terminal walkthrough. The CLI skipped immutable attestation because this checkout has no ARRIVE lock.

## Check for Understanding

1. In the bowling project, which word is pending and what happens if you try to call it?
2. Predict both the result and stored pins after seven and four under the saved and proposed revisions. Which step first distinguishes the bodies?
3. Trace a trusted model reply through the worker and the independent verification gate. What happens if the caller changes during generation?
4. Which actions change only the review session? Which file changes for an ordinary word and which changes for a goal?
5. Why does a passed type check permit a result of 0 when the required rejection code is −2? How would you detect a rejected roll that still wrote state?
