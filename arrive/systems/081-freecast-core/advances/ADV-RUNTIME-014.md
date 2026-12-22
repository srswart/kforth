---
advance:
  id: "ADV-RUNTIME-014"
  title: "Select budget policy at the command or host entry"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "core", "backend", "arm64", "linux", "repl", "web"]
  started_at: "2026-12-22T05:31:06.189209+00:00"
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

Standalone commands can run beyond the interactive limit and can be built with an explicit finite limit.

Depends on [ADV-RUNTIME-013](ADV-RUNTIME-013.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Implement proposed build --steps=N|unlimited through file, project and locked bundle. Specify a zero-step finite budget and range before parsing, with consistent handling above 2^32 on 32-bit hosts. Encode the policy in the artifact and build identity. Version the native command/runtime descriptor, archive, probe and kit together. Preserve legal inputs, fixed resource limits and bounded test/law, debugger, REPL, staging and Wasm entry behavior.

## Acceptance and evidence

Exercise pure math and spawning commands with tiny, large and unlimited budgets on Rust-native, WASI and each native-direct CPU. Test 0, 1, 2^32, overflow, invalid flags and wrong-ABI kits. Compare the ninth live job and 65th lifetime start under command and bounded policies. Freeze pure Wasm exports before deciding an explicit override. Confirm repeated entries reset policy, child work shares the submission, saved sessions resume correctly, and failed builds preserve the last good artifact.

## Risk and rollback

Release the recommended unlimited step/start command defaults only with cancellation and resource-boundary coverage. A finite default remains a policy fallback.

## Check for Understanding

1. What does --steps=0 do at the first instruction?
2. How can a command start 65 short jobs without having nine live jobs?
3. Where could setting metered=false silently disable text accounting?
4. What packed representation distinguishes unlimited from a finite count above four billion?
