---
advance:
  id: "ADV-WIT-010"
  title: "Qualify the wrapper-free bowling service on wasmCloud"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "hosts", "core", "stdlib"]
  started_at: "2026-12-21T12:18:13.905231+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [software, quality, performance]
  work_products: [test_automation]
  status: planned
---

## Objective

Run the downstream scoring contract through a kforth-only application under wash dev. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-009](ADV-WIT-009.md), [ADV-STDLIB-006](ADV-STDLIB-006.md).

The external prerequisite is a consumer revision implementing the scorer, request parser and response writer in kforth. The downstream checkout inspected at planning time still had the starter caller. Record the consuming revision and retire its handwritten HTTP adapter when adopting the new target. Until that version runs under wasmCloud, record the consumer gate as pending.

## Outcome

Replay the consumer brief’s 13 valid and five invalid games in interpreter and compiled application tests and over real HTTP. Require 167 and complete=true for the mixed fixture, running total for incomplete games, 400 for malformed JSON and 422 with the offending index for a rule violation. Repeat after an invalid request. Fail the harness on a deliberately wrong score.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Keep the downstream bowling project responsible for scoring rules. Run its public fixture matrix against a versioned consumer checkout and a kforth-built component. Record revisions and tool versions.
- [ ] Automate startup, readiness, loopback requests, cleanup and a fresh rebuild. Inspect the build inputs for a handwritten handler or composition step. Record payload sizes, bounded memory and latency for small and largest supported requests.

## Risk + Rollback

A failed acceptance run keeps downstream on its last verified integration until the recorded failing case passes.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.
- [ ] Record the independent HTTP oracle, resource cleanup and limit tests, sample counts and timings, and the disposition of any failed case.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. Which fixture exposes double-counted fill balls?
2. How does the test distinguish malformed input from an illegal roll?
3. What demonstrates request isolation after a failed game?
4. Which build and host evidence proves the handwritten handler has been removed?
