---
advance:
  id: "ADV-LINUX-011"
  title: "Audit the complete portable vocabulary on each Linux CPU"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "backend", "checker", "hosts"]
  started_at: "2026-12-21T19:14:26.787285+00:00"
  implementation_completed_at: "2026-12-21T19:37:40.387321+00:00"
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
  mode: evaluation
  facets: [quality]
  work_products: [test_automation]
  status: complete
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

## Observed result

Both emitters matched the published 91-row executed vocabulary table. Public command roots, retained calls, frontend coverage, wrong dispatch and UI-only exclusions passed. The test executable embeds the archive so it can be exercised on another machine. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [tests/arm64_macos/dictionaries.rs](../../../../tests/arm64_macos/dictionaries.rs) and the linked evidence.

1. How can the same answer from main conceal an unexecuted portable word?
2. Why did moving the compiled test dictionary runner to another machine expose an archive lookup problem?
3. Trace one observed word from its instrumentation byte to the call and expected result in the vocabulary table.
4. What controls must fail if a new binding is accidentally omitted from either the inventory or the fixtures?
