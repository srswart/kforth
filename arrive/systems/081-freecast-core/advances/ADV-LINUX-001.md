---
advance:
  id: "ADV-LINUX-001"
  title: "Preserve the checked native word interface across emitters"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "arm64", "backend", "checker"]
  started_at: "2026-12-21T19:14:26.720889+00:00"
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

Identify the checked data shared by the Mac and Linux emitters and isolate it behind existing frontend and backend interfaces.

Depends on [ADV-ARM64-012](ADV-ARM64-012.md), [ADV-ARM64-015](ADV-ARM64-015.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Extract reachable IDs for calls and quotations, frame cell requirements and literal descriptors only where there are two consumers. Preserve hidden caller depth, status, output slots, source spans and contract selection. Keep CPU-specific register allocation in the emitters.

## Acceptance and evidence

Run the Mac integer and parity gates before and after extraction. Use staged.kf (43), quotation.kf (42), both branches of direct-records.kf (73/37) and a rejected loan with its original span. Save both command observations and the checked ID mapping.

## Risk and rollback

Keep the existing Mac path in place until both sides of the extraction pass the same command and probe oracles.

## Check for Understanding

1. Which checked IDs keep a quoted word reachable?
2. What do status zero and result 43 mean for staged.kf?
3. Why does testing only the 73 branch miss a wrong token?
4. Which parts of a frame can x86-64 reuse without adopting AArch64 registers?
