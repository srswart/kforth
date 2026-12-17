---
advance:
  id: "ADV-HOSTS-002"
  title: "Check compiler and REPL parity on shared programs"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "web", "repl", "core"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
  implementation_completed_at: 2026-12-17T12:26:39Z
  review_time_estimate_minutes: 43
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 20
  risk_flags: []
  evidence: [tdd:red-green, tests:e2e]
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

Check compiler and REPL parity on shared programs.

## Behavioral Change

Compare native and browser sessions with compiled examples.

## Planned Implementation Tasks

- [x] Confirm the work branch and inspect affected components.
- [x] Compare native and browser sessions with compiled examples.
- [x] Run negative cases and add the interactive suite to CI.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

A shared expectation could mask divergence. Keep independent answers and retain the compiled suite.

## Evidence

- [x] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

Reused the existing host suite's four fixture oracles without preparatory changes. After the initial missing parity check failed, the new runner verified native output, terminal replies and browser calls against the expected results for all four programs. An intentionally incorrect expectation of 143 for square(12) failed with the actual 144. Four invalid fixtures produced the same diagnostics across all three frontends.

All 46 Rust tests passed in debug and release. Formatting, native and Wasm Clippy, the 12 compiled host combinations and the browser suite passed locally with rustc 1.100.1, Chromium 156.0.8078.79 and Wasmtime 36.0.6. The [interactive contract](../../../../docs/tech-direction/repl-contract.md) describes the state boundaries. CI now runs both suites. The checkout lacks the ARRIVE rule bundle and lock for PR rule checks and attestation.

## Check for Understanding

- Which cases cover mutation after release?
- How would an incorrect REPL result fail CI?
