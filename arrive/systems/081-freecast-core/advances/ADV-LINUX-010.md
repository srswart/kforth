---
advance:
  id: "ADV-LINUX-010"
  title: "Replay the downstream bowling scorer on Linux"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "runtime", "hosts"]
  started_at: "2026-12-21T19:14:26.780888+00:00"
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

Verify the real consumer scoring behavior on both CPU families, including exact reply bytes and recovery after a rejected request.

Depends on [ADV-LINUX-007](ADV-LINUX-007.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Evaluation procedure

Parameterize the existing scorer adapter for Linux, identify the downstream revision and source digest, and run the unchanged body assertions and fixed byte corpus in one retained store per target. Keep HTTP transport in the consumer.

## Acceptance and evidence

At the reference scorer revision 7d0f1fd, require the existing 129 body checks and 11 exact status/payload frames on each Linux target, including 1,719 bytes of padded input, a full MiB and valid input after rejection. Flip one reply byte with the status intact and require the verifier to fail.

## Risk and rollback

Record a missing consumer checkout or mismatched source digest as an open scorer gate.

## Check for Understanding

1. What result is lost if a test records only HTTP-like status?
2. How does a request after a failure exercise retained state?
3. Which adapter owns the reply buffer after handle returns?
4. If the downstream scorer changes, which frozen input and expected-output evidence needs review?
