---
advance:
  id: "ADV-BACKEND-023"
  title: "Fold safe integer constants and select native immediates"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.230436+00:00"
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
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

Constant words and proven integer inputs produce simpler direct code with identical runtime diagnostics.

Depends on [ADV-BACKEND-022](ADV-BACKEND-022.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Propagate constants across valid paths, joining facts conservatively. Replace eligible one-literal calls while retaining callee and call costs. Fold wrapping arithmetic and widened division through the reference semantics. E1 selects legal target immediates and removes checks only with proof the operand is valid. Direct Wasm consumes the shared transform.

## Acceptance and evidence

At both levels compare shift counts −1, 0, 13, 31, 32, zero division, MIN/-1, signed scaled division and overflow. Preserve the original trap byte for invalid known inputs. Disassemble one xorshift loop per ISA, including a dynamic-count counterexample. Check exact steps on both sides of a transformed constant call.

## Risk and rollback

Disable the relevant rewrite or immediate selection on any mismatch.

## Check for Understanding

1. Which checks can disappear for 13 lshift?
2. Which check must survive a known zero divisor?
3. What constant fact survives a join of 13 and 32?
4. Which original steps pay for an inlined literal word?
