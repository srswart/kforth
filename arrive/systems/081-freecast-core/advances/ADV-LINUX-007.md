---
advance:
  id: "ADV-LINUX-007"
  title: "Run owned resources and compiled probes on both Linux CPUs"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "runtime", "arm64", "backend"]
  started_at: "2026-12-21T19:14:26.761373+00:00"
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

Build and test cells, strings, buffers, byte spans and ownership-preserving calls through the Linux commands and probe hosts.

Depends on [ADV-LINUX-006](ADV-LINUX-006.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Connect both emitters to the shared runtime and command transaction. Implement the architecture-specific helper calls, probe table and literal descriptors. Add both targets to kforth test and preserve seed, source location, buffered output and state rollback across tuples.

## Acceptance and evidence

Run borrowed.kf, buffer.kf, byte-span.kf and the failing-loan corpus. Observe one release after a moved owner is dropped or unwound. Follow a failing probe with a good probe in the same process and check restored slots, cell and output. Record malformed probe protocol separately from a language failure.

## Risk and rollback

Restrict failing owned operations until rollback and owner release are independently observed.

## Check for Understanding

1. Which operations on an owned buffer need a runtime handle?
2. Why does a saved shared loan have to fail before assembly?
3. Where should an emitted byte go when a later read traps?
4. How would you distinguish a lost probe response from a reported trap?
