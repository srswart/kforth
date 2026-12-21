---
advance:
  id: "ADV-ARM64-006"
  title: "Qualify the native bowling scorer with owned requests"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "runtime", "hosts"]
  started_at: "2026-12-21T17:46:34.233328+00:00"
  implementation_completed_at: "2026-12-21T18:22:44.572850+00:00"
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

A native test adapter invokes the actual downstream checked scorer and observes its reply bytes and status across repeated requests.

Depends on [ADV-ARM64-005](ADV-ARM64-005.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The test-only native host calls the downstream checked Buffer entry and status accessor on one persistent store. Both Wasm reference hosts exercise the same ordered corpus. Requests and replies carry explicit lengths, including at the 1 MiB boundary.

## Evaluation procedure

- [x] Build the sibling scorer revision with the ARM64 command/test adapter. Record both revisions and build options; pass bounded owned input, copy the exact reply and inspect status on the same context.
- [x] Run the project body tests and a differential exact-reply corpus. Include successful, rejected and malformed requests, both historic padding lengths, mixed JSON whitespace and the 1 MiB limit. Keep the WIT HTTP deployment on its own target.

## Acceptance and evidence

The ARM64 and native body tests each passed all 129 checks at seed 42, including three laws with 256 applicable draws each. The native adapter, Rust-backed Wasm and direct Wasm matched each independent expected status and payload for 11 requests. A changed reply byte with the same status failed verification. The bounded native host refused a 1 MiB + 1 input before publication. Both Wasm targets passed their separate WIT checks. The [qualification record](../../../../docs/evaluations/arm64-resources.md) preserves both revisions, source digest, build settings, corpus and replay commands.

[Runnable exercise and answers](../../../../docs/learning/arm64-resources.md) · [Qualification and reproduction commands](../../../../docs/evaluations/arm64-resources.md)

## Risk and rollback

Keep the adapter test-only. Classify a missing consumer checkout as an unexecuted gate and retain its last qualified revision.

## Check for Understanding

1. Why does [the verifier](../../../../tests/arm64_macos/scorer.py) compare each frame with an expected byte literal before reporting the digest?
2. Trace a 422 request through [the native host](../../../../tests/arm64_macos/scorer.c). What should survive between `handle` and `status`, and which bytes must already have been copied?
3. Predict the two replies when a valid zero game ends with a tab and when it ends with form feed. Which bytes does the [corpus](../../../../tests/arm64_macos/scorer.py) assert?
4. What distinguishes the observation for 1 MiB of accepted input from the one-byte-larger host refusal? Which of those outcomes has a scorer HTTP status?
