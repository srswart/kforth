---
advance:
  id: "ADV-ARM64-005"
  title: "Run compiled assertions and isolate a failed probe"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "core", "hosts", "runtime"]
  started_at: "2026-12-21T17:46:34.226875+00:00"
  implementation_completed_at: "2026-12-21T18:22:44.572850+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tdd:red-green", "tests:integration", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

kforth test can execute ARM64 examples, capture stack observations and distinguish a reported kforth trap from a crashed process.

Depends on [ADV-ARM64-004](ADV-ARM64-004.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The ARM target accepts the existing test command. The frontend builds the private harness once. Native assembly publishes all checked result slots in order. The same host generates law draws and compares observations. Each tuple has its own metered context. Malformed records, missing observations and process failure stop the runner.

## Planned implementation tasks

- [x] Connect the native target to the existing harness, test driver and observation protocol. Preserve result widths, source locations, per-probe state and batched invocation order. Reuse host-side assertion and seeded law generation so existing scorer laws can run through this probe protocol.
- [x] Treat process death or malformed output as a runner failure. Test a successful probe after a failed probe and validate clean disposal of draft state.

## Acceptance and evidence

The original CLI rejected the ARM test target. All 11 byte-span assertions pass on ARM64 and Rust-backed native. Both reached the same law summaries for seeds 42 and 179 on the isolation fixture. A single runner process received four tuples and returned a zero-divisor trap, [-1], the trap again and [-1]. Output staged before the trap did not appear. A reversed expected pair, missing observation, truncated record and unsuccessful process exit have distinct failing controls. The discarded-state regression agrees with native when a probe briefly retains more than 2 MiB.

[Runnable exercise and answers](../../../../docs/learning/arm64-resources.md) · [Qualification and reproduction commands](../../../../docs/evaluations/arm64-resources.md)

## Risk and rollback

Disable the ARM test runner independently if malformed frames are accepted. Never turn a process failure into a passing trap assertion.

## Check for Understanding

1. Follow `T{ 1 2 -> 2 1 }T` through the [probe emitter](../../../../src/backend/arm64_macos/mod.rs). In which order does the host receive the slots?
2. Predict all four records in [test_trap_then_success_in_one_batch](../../../../tests/arm64_macos/resources.py). What would leaked cells or staged text change?
3. Why may an isolated probe exceed the retained-state limit at exit while an exported call with the same storage fails to commit? Trace the decision in [the runtime](../../../../crates/kforth-arm64-runtime/src/lib.rs).
4. A runner exits successfully with no line for an expected trap. Which [host check](../../../../src/driver/test.rs) classifies that outcome, and how does it differ from a wrong returned integer?
