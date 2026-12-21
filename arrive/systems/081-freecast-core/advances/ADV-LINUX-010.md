---
advance:
  id: "ADV-LINUX-010"
  title: "Replay the downstream bowling scorer on Linux"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "runtime", "hosts"]
  started_at: "2026-12-21T19:14:26.780888+00:00"
  implementation_completed_at: "2026-12-21T19:37:40.387066+00:00"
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

Verify the real consumer scoring behavior on both CPU families, including exact reply bytes and recovery after a rejected request.

Depends on [ADV-LINUX-007](ADV-LINUX-007.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Evaluation procedure

Parameterize the existing scorer adapter for Linux, identify the downstream revision and source digest, and run the unchanged body assertions and fixed byte corpus in one retained store per target. Keep HTTP transport in the consumer.

## Acceptance and evidence

At the reference scorer revision 7d0f1fd, require the existing 129 body checks and 11 exact status/payload frames on each Linux target, including 1,719 bytes of padded input, a full MiB and valid input after rejection. Flip one reply byte with the status intact and require the verifier to fail.

## Risk and rollback

Record a missing consumer checkout or mismatched source digest as an open scorer gate.

## Observed result

The unchanged scorer passed 129 assertions, three seeded laws and eleven independent status-and-byte comparisons on each CPU. The 1,719-byte and full-MiB requests succeeded. Flipping one byte of an otherwise successful reply failed the oracle. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [tests/arm64_macos/scorer.py](../../../../tests/arm64_macos/scorer.py) and the linked evidence.

1. Predict the reply to the full game and the padded zero game. Which two fields must the frame verifier compare?
2. Trace a bad roll followed by a valid request in the same adapter. What leaked state could change the second output?
3. What would a status-only test report for the one-byte mutation?
4. How would you distinguish an oversized adapter input from a handled malformed JSON request?
