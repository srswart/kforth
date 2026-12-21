---
advance:
  id: "ADV-BACKEND-020"
  title: "Export owned values and skip read-only snapshots on direct Wasm"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "wit", "runtime", "hosts"]
  started_at: "2026-12-21T14:31:04.089781+00:00"
  implementation_completed_at: "2026-12-21T14:37:07.859442+00:00"
  review_time_estimate_minutes: 122
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 70
  risk_flags: ["public_api"]
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---


## Objective

Build the downstream bowling component through direct emission with the Stage 1 owned export contract. Keep scalar readers independent of retained byte volume. Depends on [ADV-WIT-002](ADV-WIT-002.md).

## Behavioral Change

A direct host can pass owned Buffer and UTF-8 String inputs and results using the same WIT as Rust-backed Wasm. Read-only exports follow the committed table. An export that can modify it still commits or rolls back the entire attempt.

## Planned Implementation Tasks

- [x] Reproduce the caller's size sweep and trace the two copies.
- [x] Run the read-only fuel test red, then route readers to the committed bank.
- [x] Share export validation and emit checked allocation, owner lifting and result release.
- [x] Wrap both targets against the existing WIT, replay the downstream scorer, install the CLI and run the guide in a new project.

## Bug Fixes

Constant and cell-reader costs formerly grew with unrelated retained buffer bytes. The [fuel regression](../../../../tests/direct.rs) holds both word bodies fixed while changing the buffer size.

## Risk + Rollback

Read classification must propagate possible writes through calls. Uncertain dispatch retains the writing path. The raw exchange must keep both staged arguments and published results alive across host calls. For rollback, revert the owned adapter before the reader optimization. The original Rust-backed target also accepts the downstream WIT.

## Evidence

- [x] The old direct backend exhausted the fuel budget. The replacement passes exact size-independent fuel and rollback assertions.
- [x] Both WIT worlds validate and return the expected text and binary values. The raw fixture exercises staging, UTF-8 validation, limits, rollback and post-return.
- [x] [Local scorer results, methodology and reproduction](../../../../docs/evaluations/direct-owned-exports.md). Full Rust workspace, strict Clippy, formatting and Wasm compiler target checked locally.

## Changes Made

Review the reader classification and cell bank selection in `ebf1641`, then the owned exchange and host fixtures in `3e5b067`. ARRIVE scored the combined implementation against `66a2bb5` at 70 (red), with an estimated 122-minute review. The [lesson](../../../../docs/learning/wasm-exports.md) separates storage rollback from the host's obligation to release a successful result. [Reviewed CFUNote](../../../evidence/ADV-BACKEND-020.json).

## Check for Understanding

1. In the [fuel test](../../../../tests/direct.rs), which value is on the stack after the reader returns, and why should growing the unused buffer leave the fuel count unchanged?
2. Follow a call from a wrapper through two helpers to a cell write in the [emitter](../../../../src/backend/direct.rs). Where does the classification propagate? What happens at an execution token?
3. A caller stages two arguments, invokes a scalar that allocates scratch, then grows the second argument. How does the [direct exchange](../../../../src/backend/direct/exchange.rs) keep both inputs readable?
4. In the [raw host](../../../../tests/components/core.cjs), what happens if the wrong post-return runs? Give a sequence that recovers the original bytes and admits another call.
5. Why does the [81-call bowling fixture](../../../../docs/evaluations/direct-owned-exports.md) still pay for its inbox? Predict what changes when the host supplies one owned body.
