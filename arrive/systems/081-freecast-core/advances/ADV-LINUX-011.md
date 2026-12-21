---
advance:
  id: "ADV-LINUX-011"
  title: "Audit the complete portable vocabulary on each Linux CPU"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "backend", "checker", "hosts"]
  started_at: "2026-12-21T19:14:26.787285+00:00"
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
  mode: evaluation
  facets: [quality]
  work_products: [test_automation]
  status: planned
---

## Objective

Publish per-architecture parity matrices and a disposition for each difference against Rust-backed native and the existing Wasm policies.

Depends on [ADV-LINUX-008](ADV-LINUX-008.md), [ADV-LINUX-009](ADV-LINUX-009.md), [ADV-LINUX-010](ADV-LINUX-010.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Evaluation procedure

Derive fixtures from the checker inventory and independent host oracles. Trace actual executed spellings, frontend expansions, indirect calls and binding sites. Classify UI-only words and test-host exports separately. Keep the existing Darwin and Wasm checks in the regression suite.

## Acceptance and evidence

Start with the published 71 command roots, 604 portable export observations and 91 runtime/binding spellings. Regenerate counts from the current inventory and explain changes. Check both permit settings. Require removal of a fixture or changing a dispatch target to fail even if main still returns the expected number.

## Risk and rollback

Keep each missing or divergent spelling visible in the matrix until its behavior has a passing oracle or a documented host policy.

## Check for Understanding

1. Which checked words expand before any assembler runs?
2. Why can an uncalled body give a false coverage result?
3. Where does the native oracle differ from direct Wasm under resource limits?
4. How would you add a new portable binding and demonstrate that each emitter actually executed it?
