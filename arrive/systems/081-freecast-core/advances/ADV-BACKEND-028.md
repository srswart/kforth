---
advance:
  id: "ADV-BACKEND-028"
  title: "Keep compatible loop values in the same register"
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

The native allocator reuses compatible registers for loop-carried scalar values, reducing repeated renaming in xorshift.

Depends on [ADV-BACKEND-027](ADV-BACKEND-027.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Implementation

The native allocator shortens eligible loop-header intervals to their last mention on a straight path. It prefers a compatible header register for its replacement and allows a small set of read-before-write scalar instructions to reuse a dying operand. Interference, nesting, parallel sources, values live after exit and spill pressure constrain those choices.

## Acceptance and evidence

The allocation test checks all three xorshift back-edge homes. Its linked ARM64 loop shrank from 22 instructions to 18. The zero/one/two-trip pressure fixture, saved return-stack input, nested and alternate paths passed. The doubling graph stayed within its size gate on all three targets. [Measurements and reproduction](../../../../docs/evaluations/native-loop-efficiency.md) · [Runnable lesson](../../../../docs/learning/native-loops.md)

## Risk and rollback

Incorrect reuse can surface only on a later iteration. Disable preferences independently while retaining the tested parallel-copy scheduler.

## Check for Understanding

1. What stack does `7 invariant-loop` leave after three trips? Which value must be kept even when its last written read precedes other instructions?
2. Trace one xorshift input/result pair through `loop_homes.rs` and the interference check in `allocation.rs`. When can a result take a dying operand’s register?
3. The pressure fixture accidentally skips every swap. Which of its three trip counts detects that mistake, and why?
4. If an old header value also feeds another back-edge destination, which condition blocks shortening? What changes when the value is observed after exit?
