---
advance:
  id: "ADV-ARM64-017"
  title: "Lower proven power-of-two quotients on AArch64"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "backend", "linux"]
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

Mandelbrot uses shifts for eligible fixed-point quotients on Apple and GNU/Linux AArch64.

Depends on [ADV-HOSTS-025](ADV-HOSTS-025.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Planned outcome

In src/backend/arm64_macos/integer.rs use an existing proven positive divisor and quotient result. Preserve a signed 64-bit product, correction toward zero and final i32 narrowing. Use an uncorrected square only with proof of identical input values. Start with the existing lowering for every unsupported shape.

## Acceptance and evidence

Add a table against src/runtime/division.rs covering both signs, nonmultiples, divisor one, large powers, i32 extrema and overflow on narrowing. Disassemble a dynamic-divisor control and a positive power-of-two control. Compare finite exhaustion and zero-divisor diagnostics at both levels. Rerun the frozen Mandelbrot on both ARM64 targets.

## Risk and rollback

A wrong sign correction rounds negative values down. Disable just the specialization if any differential case fails.

## Check for Understanding

1. Predict the stack after -7 3 4 */. How does a plain arithmetic shift get a different answer?
2. Where in integer.rs is the widened product formed, and at what point may it narrow?
3. Which proof lets a squared signed input skip the negative-product correction?
4. How should an unknown divisor that becomes zero behave, including under a small step budget?
