---
advance:
  id: "ADV-CHECKER-004"
  title: "Check interactive submissions against a typed stack"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
  implementation_completed_at: 2026-12-17T12:10:58Z
  review_time_estimate_minutes: 28
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 11
  risk_flags: []
  evidence: [tdd:red-green, tests:unit]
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

Check interactive submissions against a typed stack.

## Behavioral Change

Parse leading definitions and a free expression with original spans.

## Planned Implementation Tasks

- [x] Confirm the work branch and inspect affected components.
- [x] Parse leading definitions and a free expression with original spans.
- [x] Share the checker with file mode and reject live loans at submission end.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

A prompt could accidentally weaken file validation. Remove the interactive entry point and retain file checks.

## Evidence

- [x] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

Separated body checking in a tidy commit and reran the previous 34 tests. The new tests first failed on the missing submission checker. All 23 library tests now pass, including free expressions, multiple results, diagnostic spans and rejection of a live loan. File mode still requires definitions.

## Check for Understanding

- Which return restrictions apply only to a named word?
- How does a prompt reuse the existing stack types?
