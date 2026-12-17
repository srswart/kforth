---
advance:
  id: "ADV-REPL-001"
  title: "Keep the dictionary and data stack across submissions"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "runtime", "checker", "core"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
  implementation_completed_at: 2026-12-17T12:13:53Z
  review_time_estimate_minutes: 59
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 31
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:integration]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tdd:
      status: applied
  status: complete
---

## Objective

Keep the dictionary and data stack across submissions.

## Behavioral Change

Commit successful changes together and preserve state on errors.

## Planned Implementation Tasks

- [x] Confirm the work branch and inspect affected components.
- [x] Commit successful changes together and preserve state on errors.
- [x] Support inspection, clear, reset and multiline input.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

Invalid input could corrupt stored definitions. Discard the candidate and preserve the live session.

## Evidence

- [x] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

Moved diagnostic rendering into the library before adding the session. The failing import in the integration test was resolved with Session. All 43 tests passed, including rollback after a write followed by budget exhaustion, quoted semicolons, fresh editor runs, and Unicode spans. The [updated CFUNote](../../../evidence/ADV-REPL-001.json) replaces the old driver link.

## Check for Understanding

- Where does the session commit its changes?
- How does clear differ from reset?
