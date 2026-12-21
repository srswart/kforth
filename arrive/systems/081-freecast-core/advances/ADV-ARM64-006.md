---
advance:
  id: "ADV-ARM64-006"
  title: "Qualify the native bowling scorer with owned requests"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "runtime", "hosts"]
  started_at: "2026-12-21T17:46:34.233328+00:00"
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

A native test adapter invokes the actual downstream checked scorer and observes its reply bytes and status across repeated requests.

Depends on [ADV-ARM64-005](ADV-ARM64-005.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Evaluation procedure

- [ ] Build the sibling scorer revision with the ARM64 command/test adapter. Record both revisions and build options; pass bounded owned input, copy the exact reply and inspect status on the same context.
- [ ] Run the project body tests and a differential exact-reply corpus. Include successful, rejected and malformed requests, both historic padding lengths, mixed JSON whitespace and the 1 MiB limit. Keep the WIT HTTP deployment on its own target.

## Acceptance and evidence

Compare the Rust-backed native body tests and both Wasm reference replies. Require 200 and exactly {"score":0,"complete":false} for the padded zero game, 422 for [7,4], and 200 on the next valid call. Reject form feed as JSON whitespace. Record byte-for-byte comparisons, not only status totals.

From the kforth checkout with the sibling scorer present, run the body-test oracle below. Set `KFORTH_ACCEPT_TARGET=arm64-macos-direct` to exercise the planned target. The exact-reply host adapter is a separate deliverable of this advance.

```sh
kforth test --project ../083-wasm-test --seed 42 --target "${KFORTH_ACCEPT_TARGET:-native}"
```

## Risk and rollback

Keep the adapter test-only. Classify a missing consumer checkout as an unexecuted gate and retain its last qualified revision.

## Check for Understanding

1. Why compare the reply bytes as well as status?
2. What must survive between handle and status?
3. Which whitespace fixture catches a class table that includes form feed?
4. How would a second valid request expose a leaked failed transaction?
