---
advance:
  id: "ADV-LINUX-001"
  title: "Preserve the checked native word interface across emitters"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "arm64", "backend", "checker"]
  started_at: "2026-12-21T19:14:26.720889+00:00"
  implementation_completed_at: "2026-12-21T19:37:40.384674+00:00"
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

Identify the checked data shared by the Mac and Linux emitters and isolate it behind existing frontend and backend interfaces.

Depends on [ADV-ARM64-012](ADV-ARM64-012.md), [ADV-ARM64-015](ADV-ARM64-015.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Extract reachable IDs for calls and quotations, frame cell requirements and literal descriptors only where there are two consumers. Preserve hidden caller depth, status, output slots, source spans and contract selection. Keep CPU-specific register allocation in the emitters.

## Acceptance and evidence

Run the Mac integer and parity gates before and after extraction. Use staged.kf (43), quotation.kf (42), both branches of direct-records.kf (73/37) and a rejected loan with its original span. Save both command observations and the checked ID mapping.

## Risk and rollback

Keep the existing Mac path in place until both sides of the extraction pass the same command and probe oracles.

## Observed result

Both emitters walk the checked call and quotation IDs. The shared frame assigns one four-byte home per value and separate pointer-width context and return slots. Staged, quotation and two-way dispatch controls also passed the Darwin regression run. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [src/backend/arm64_macos/mod.rs](../../../../src/backend/arm64_macos/mod.rs) and the linked evidence.

1. Follow the reachable-word walk from a quotation to its body. Which ID would disappear if only ordinary calls contributed roots?
2. Predict the output slot and machine status when the staged fixture computes 43.
3. Trace the moves for a pair of live cells across a branch join. What would an in-place swap overwrite?
4. Why can a test for the 73 branch pass when the 37 branch selects the wrong word?
