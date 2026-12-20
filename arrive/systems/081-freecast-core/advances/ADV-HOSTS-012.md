---
advance:
  id: "ADV-HOSTS-012"
  title: "Measure the full backend and document the target decision"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 75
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
  facets: [performance]
  work_products: [performance_harness]
  status: in_progress
---

## Objective

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/wasm-performance.md) · Follows [ADV-HOSTS-011](ADV-HOSTS-011.md)

Reassess the Phase 15 experiment after semantic coverage is complete and record whether direct emission is ready for wider use.

## Outcome

Readers can compare build time, startup, throughput and artifact size with a matched Rust reference and see the costs of richer programs.

## Planned Work

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Reproduce the frozen Phase 15 workload in `tests/perf` and preregister separate branch, managed-storage and output cases with independent answers.
- [ ] Record raw samples, tool versions, digests and correctness results under `docs/evaluations`. Document supported targets and keep a default change subject to a separate decision.

## Bug Fixes

No defect recorded at planning time.

## Performance Question or Hypothesis

Does direct compilation still reduce time to first correct result once the language and helper set are complete?

## Workload Model

Preserve the math and signed-division inputs, warmup and call counts. Report the new workloads separately with fixed inputs, state resets and trap checks outside timed loops.

## Environment

Use the same release CLI on one idle host. Record CPU, OS, Node and Rust versions, flags and cache conditions. Alternate backend order for seven serialized rounds.

## Measures and Thresholds

Publish medians, full ranges and bytes. Flag a timing difference only for a median change of at least 20% relative to Rust and disjoint ranges. Correctness is mandatory.

## Baseline and Comparison

Rerun Rust alongside direct on the same revision. Keep the historical Phase 15 report intact and the REPL timings separate.

## Findings and Limitations

Record findings after measurement. Identify host-specific effects, compilation costs excluded from each clock and remaining gaps in workload coverage.

## Risk + Rollback

Mixing hosts or workloads can suggest a false improvement. Discard unmatched runs, rerun paired samples and retain the existing CLI defaults.

## Evidence

- [ ] Publish matched cold, warm, startup, repeated-call and byte measurements for both routes, plus the parity report and a reasoned recommendation.
- [ ] Reject deliberately wrong answers before timing. Explain overlapping ranges, regressions and outliers even when the median favors direct emission.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What must `calculate(3,4)` return before its timing can count?
2. Where does `tests/perf` separate module startup from hot invocations?
3. Why would a 25% median gain with overlapping ranges miss the recorded decision rule?
4. What extra measurements would you need before projecting Node results onto a phone?
