---
advance:
  id: "ADV-HOSTS-025"
  title: "Qualify optimizer defaults per target"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "runtime", "backend", "arm64", "linux", "web"]
  started_at: "2026-12-22T05:31:06.286092+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 45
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
  facets: [performance, security, quality]
  work_products: [performance_harness]
  status: planned
---

## Objective

Each direct target has a documented default-level decision, behavioral evidence, defensive checks and a same-host performance report.

Depends on [ADV-BACKEND-026](ADV-BACKEND-026.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Replay contracts, loans, tasks, resource exhaustion, rollback, source/ABI integrity, install/replace and the downstream scorer. Exercise malformed flags, oversized finite counts and bounded compile-time growth. Compare both levels to a same-host reference on every applicable target. Keep source stepping, Rust-backed references and opt=0 available.

## Acceptance and evidence

Require exact four-kernel sums and direct/Rust-native ≤2.5 separately per kernel and native target. Retain the ≤1.30 metering and ≤0.65 native worker gates and previous host floors. Report build latency, artifact size, RSS, wall time, variability and bounded code growth. Run the existing direct Wasm/browser gates for its separate promotion decision. Document evidence or deferral per target before changing its default.

## Risk and rollback

Leave an unqualified target at level zero and preserve --opt=0 for diagnosis or rollback after promotion.

## Check for Understanding

1. Which measurements would justify promoting one CPU and deferring another?
2. What checks protect loans after a faster machine-level path is selected?
3. Which missing comparison makes a 2.5× result inconclusive?
4. How would you restore the old lowering and replay the same failing program?
