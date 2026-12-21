---
advance:
  id: "ADV-WIT-001"
  title: "Agree the owned-byte export ABI"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "checker", "backend", "hosts"]
  started_at: "2026-12-21T12:18:13.838731+00:00"
  implementation_completed_at: "2026-12-21T12:27:04Z"
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["review:owner", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: investigation
  facets: [software]
  work_products: []
  status: complete
---

## Objective

Approve the Stage 1 memory and ownership contract with the kforth maintainer and the downstream caller. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

## Outcome

A reviewer can reproduce the scalar baseline in the design note and sign off or request changes against each open ownership decision. Record that decision and the fixture versions before starting the export change.

## Planned Implementation Tasks

- [x] Confirm the advance branch and inspect affected CFUNotes.
- [x] Attach before-change inventory for a scalar module and the two rejected Buffer signatures on both compiler paths.
- [x] Freeze small WIT fixtures, expected core signatures and examples of allocation, lift, post-return, trap cleanup and repeated calls. Record the ceilings and proposed backend scope.

## Risk + Rollback

A disagreement changes the design and fixtures while the existing scalar path remains available.

## Evidence

- [x] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.
- [x] Record the maintainer decision and the accepted ABI and backend scope.

## Bug Fixes

None recorded at planning time.

## Changes Made

2026-12-21 · The maintainer approved the copying ABI for Rust-backed wasm. The [written contract](../../../../docs/tech-direction/wasm-components.md) sets the allocation bounds, commit point and result lifetime. The [byte](../../../../tests/components/bytes.wit) and [text](../../../../tests/components/text.wit) worlds are frozen acceptance fixtures.

## Check for Understanding

1. Predict the raw bytes of a reversed UTF-8 é. Could that be returned as WIT string?
2. Why does a scalar Wasmtime invocation give no evidence about the lifetime of a returned list?
3. Walk the ownership transfer between host, checked body and post-return.
4. Where would a direct-backend adapter have to place a payload so it survives its arena reset?
