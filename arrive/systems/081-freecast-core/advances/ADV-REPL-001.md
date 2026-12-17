---
advance:
  id: "ADV-REPL-001"
  title: "Keep the dictionary and data stack across submissions"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "runtime", "checker", "core"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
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

Keep the dictionary and data stack across submissions.

## Behavioral Change

Commit successful changes together and preserve state on errors.

## Planned Implementation Tasks

- [ ] Confirm the work branch and inspect affected components.
- [ ] Commit successful changes together and preserve state on errors.
- [ ] Support inspection, clear, reset and multiline input.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

Invalid input could corrupt stored definitions. Discard the candidate and preserve the live session.

## Evidence

- [ ] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

Implementation pending.

## Check for Understanding

- Where does the session commit its changes?
- How does clear differ from reset?
