---
advance:
  id: "ADV-ARM64-017"
  title: "Lower proven power-of-two quotients on AArch64"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "backend", "linux"]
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

Mandelbrot uses shifts for eligible fixed-point quotients on Apple and GNU/Linux AArch64.

Depends on [ADV-HOSTS-025](ADV-HOSTS-025.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Implementation

The AArch64 integer emitter recognizes a proven positive power-of-two divisor for quotient-only operations. It sign-extends an i32 dividend or forms the full signed product before correction and shift. Equal checked operands prove a square. General division still handles negative or dynamic divisors, remainders and two-result operations.

## Acceptance and evidence

The 126-case runtime-oracle table passed at levels zero and one on both ARM hosts. The public boundary control compares both levels through exhaustion, success and a dynamic zero trap. Five signed divisions disappeared from the linked Mandelbrot pixel loop. The division stage alone reduced its macOS median from 568 to 344 ms. [Measurements and reproduction](../../../../docs/evaluations/native-loop-efficiency.md) · [Runnable lesson](../../../../docs/learning/native-loops.md)

## Risk and rollback

A wrong sign correction rounds negative values down. Disable just the specialization if any differential case fails.

## Check for Understanding

1. In the quarters fixture, predict the stack after `-7 3 4 */`. Which intermediate value would a bare shift round incorrectly?
2. Trace the widened multiply, sign correction and final shift in `integer.rs`. What would premature i32 narrowing do for two i32 extrema?
3. Which value-identity check allows a square to skip the correction? Would equal values in two independent variables meet it?
4. The signed-power probe in `tests/bench/optimization.py` contains `n @ 3 4 */`. What happens at budgets five and six? How would you distinguish an accounting error from an arithmetic error?
