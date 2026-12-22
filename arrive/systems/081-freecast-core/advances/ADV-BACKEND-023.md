---
advance:
  id: "ADV-BACKEND-023"
  title: "Fold safe integer constants and select native immediates"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.230436+00:00"
  implementation_completed_at: "2026-12-22T06:52:56.571518+00:00"
  review_time_estimate_minutes: 45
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
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Constant words and proven integer inputs produce simpler direct code with identical runtime diagnostics.

Depends on [ADV-BACKEND-022](ADV-BACKEND-022.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

Level one evaluates known integer inputs using wrapping arithmetic, the runtime unary and binary helpers, and widened reference division for scalar quotients or remainders. Two-result division keeps its ordinary lowering. Immutable facts survive direct uses. Join and loop-carried slots are conservatively unknown. A proven divisor can supply a register constant on native. A valid shift count becomes a shift immediate on both native ISAs and an unguarded constant shift on direct Wasm.

## Acceptance and evidence

The linked shift control disassembles a full xorshift command and a count read from a variable. The boundary matrix checks −1, 0, 13, 31, 32, division by zero after discard, MIN/−1, scaled negative division and wrapping addition. A separate test checks the native guards for each ISA. Both branches of a literal-word call are run at every step limit through success. [Measurements and commands](../../../../docs/evaluations/shared-optimization.md) · [Exercise and worked trace](../../../../docs/learning/shared-optimization.md)

## Risk and rollback

Disable the relevant rewrite or immediate selection on any mismatch.

## Check for Understanding

1. Predict the result and guard for count 31, then change the literal to 32 in `tests/bench/optimization.py`. Which byte fails?
2. Follow the reference division call in `src/optimizer/scalar.rs` for MIN divided by −1. Where is the result narrowed?
3. Which fact can a branch joining 13 and 32 safely pass to `integer.rs`?
4. Read the three linked shifts in the evidence. Which check returns when the count comes from a variable?
5. Why does removing a literal load leave its original logical charge intact?
