---
advance:
  id: "ADV-BACKEND-027"
  title: "Schedule scalar loop transfers without stack staging"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "arm64", "linux"]
  started_at: "2026-12-22T09:18:05.417806+00:00"
  implementation_completed_at: "2026-12-22T09:47:03.941392+00:00"
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: ["software"]
  work_products: ["production_code"]
  status: complete
---

## Objective

Eligible register-only loop edges preserve simultaneous assignment without writing temporary stack slots.

Depends on [ADV-ARM64-017](ADV-ARM64-017.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Implementation

Frame transfers compare physical register or stack locations. A register-only edge with unique destinations drops identity moves, drains safe destinations, and uses the reserved scalar scratch to break a cycle. Disjoint mixed copies can move directly. A mixed overlap or ambiguous destination keeps full staging.

## Acceptance and evidence

All 256 four-register assignments passed a simultaneous-assignment oracle. The twelve-live-value fixture exercised spill pressure and the three-cycle fixture exposed ordering. The GCD inner loop lost four scratch-memory accesses. The independent C caller accepted all four ABI variants on all three targets and caught a removed restore. [Measurements and reproduction](../../../../docs/evaluations/native-loop-efficiency.md) · [Runnable lesson](../../../../docs/learning/native-loops.md)

## Risk and rollback

Choosing a scratch register that is still live corrupts the caller or a later copy. Select the old staged transfer for any unsupported edge.

## Check for Understanding

1. For `1 2 3 1 rotate-trips`, predict the data stack after the first trip and the final encoded result.
2. In `parallel.rs`, walk A←B, B←C, C←A. Which old value must reach scratch before writing the first destination?
3. In `frame.rs`, how would adding another destination reading old A change the schedule? When does a frame-slot transfer force staging?
4. Why can a correct GCD checksum coexist with a damaged high half of a callee-saved register? Which independent result catches the missing restore?
