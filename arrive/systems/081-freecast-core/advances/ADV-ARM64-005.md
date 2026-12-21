---
advance:
  id: "ADV-ARM64-005"
  title: "Run compiled assertions and isolate a failed probe"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "core", "hosts", "runtime"]
  started_at: "2026-12-21T17:46:34.226875+00:00"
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

kforth test can execute ARM64 examples, capture stack observations and distinguish a reported kforth trap from a crashed process.

Depends on [ADV-ARM64-004](ADV-ARM64-004.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Connect the native target to the existing harness, test driver and observation protocol. Preserve result widths, source locations, per-probe state and batched invocation order. Reuse host-side assertion and seeded law generation so existing scorer laws can run through this probe protocol.
- [ ] Treat process death or malformed output as a runner failure. Test a successful probe after a failed probe and validate clean disposal of draft state.

## Acceptance and evidence

Run kforth test tests/fixtures/byte-span.kf --target arm64-macos-direct and compare its 11 assertions with native. Inject a wrong stack value, then a runner exit with no trap record; both must fail for the appropriate reason. Compare two seeds on a deterministic fixture through the existing law driver.

## Risk and rollback

Disable the ARM test runner independently if malformed frames are accepted. Never turn a process failure into a passing trap assertion.

## Check for Understanding

1. What constitutes a recorded language trap?
2. Which result slots must a failed probe publish?
3. What would a stale cell do to the next probe?
4. How should a truncated result differ from a wrong expected integer?
