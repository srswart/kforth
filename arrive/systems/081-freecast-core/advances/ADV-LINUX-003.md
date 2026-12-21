---
advance:
  id: "ADV-LINUX-003"
  title: "Qualify the C and assembly boundary on both Linux architectures"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "arm64", "hosts"]
  started_at: "2026-12-21T19:14:26.734977+00:00"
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

Demonstrate the common private word signature against independently compiled C on both GNU/Linux hosts before enabling public commands.

Depends on [ADV-LINUX-002](ADV-LINUX-002.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Evaluation procedure

Add native Linux CI jobs and an ABI harness with a small assembly word per CPU. Exercise the context, input/output pointers, caller depth, callee-saved registers, stack alignment, a callback and a relocated descriptor table. Compare with the existing Mac command smoke test.

## Acceptance and evidence

Initialize the result slot to a sentinel. Require status zero and result 49, then deliberately return 49 through status and require the same verifier to reject the call. Inspect the linked ELF machine, interpreter and dynamic dependencies using readelf. Record architecture, toolchain and native/emulated execution separately in each result.

## Risk and rollback

Leave a platform gate open if the caller cannot validate every argument and the independent result slot.

## Check for Understanding

1. What should the sentinel hold after a successful call?
2. Which argument carries caller depth on each ABI?
3. How can a leaf pass while a callback corrupts the caller?
4. What would readelf establish on a Mac cross-assembled object and what still needs a running Linux host?
