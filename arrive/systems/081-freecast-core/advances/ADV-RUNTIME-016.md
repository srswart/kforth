---
advance:
  id: "ADV-RUNTIME-016"
  title: "Specialize the measured Buffer path or record deferral"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "backend", "arm64", "linux"]
  started_at: "2026-12-22T09:18:05.417806+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: ["software"]
  work_products: ["production_code"]
  status: planned
---

## Objective

One evidence-backed Buffer access improvement preserves the public runtime contract, or the previous helper is retained with a documented reason.

Depends on [ADV-HOSTS-027](ADV-HOSTS-027.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Planned outcome

Select the narrowest eligible read or write path identified by the profile. Reuse src/runtime/storage.rs semantics and the native owner API. If hoisting a lookup, prove the owner and storage remain valid across the whole region. Fall back at moves, shared writes, calls or other invalidation when safety cannot be established.

## Acceptance and evidence

Test unique and shared owners, loan rejection, negative and last-valid indices, invalid bytes, combined failures, copy-work exhaustion, rollback, worker transfer and cancellation. Compare fault positions, post-failure bytes and next-call behavior with level zero and Rust. Measure all three phases and full sieve. A deferral requires the decision and observations from ADV-HOSTS-027, with no production fast path claimed.

## Risk and rollback

A stale pointer or missed copy-on-write can damage another owner. Restore the existing helper for any unproven case or failed control.

## Check for Understanding

1. When both index and byte are invalid, which error does Store::write report first?
2. How can a valid one-byte store incur work proportional to the whole Buffer?
3. Trace a tentative shared write followed by failure. What should both owners observe afterward?
4. Which call inside a loop could invalidate a cached address and what should the emitter do?
