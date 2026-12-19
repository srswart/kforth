---
advance:
  id: "ADV-HOSTS-007"
  title: "Establish a reproducible performance baseline"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "core", "web"]
  started_at: "2026-12-19T12:35:19Z"
  implementation_completed_at: 2026-12-19T12:37:57Z
  review_time_estimate_minutes: 60
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 30
  risk_flags: []
  evidence: [tests:integration, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [performance]
  work_products: [performance_harness]
  practices:
    performance_measurement_integrity:
      status: applied
    performance_protocol:
      status: applied
  status: complete
---

## Objective

[Phase 15](../../../../docs/roadmap.md#phase-15) · [Build and host contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) · Follows [ADV-HOSTS-010](ADV-HOSTS-010.md)

Identify where time and space go when compiling, loading and executing a kforth program.

## Outcome

A repeatable run reports build latency, artifact bytes, startup and steady-state work separately. A faster but incorrect program cannot win a comparison.

## Planned Work

- [x] Confirm the working branch for ADV-HOSTS-007.
- [x] Select portable examples with known results and supply several input sizes at run time. Include an arithmetic kernel suitable for a direct emitter.
- [x] Measure cold and warm builds separately. Record binaries, build settings, browser or engine versions and raw observations.
- [x] Explain how a compiler can fold a constant benchmark. Include an input-dependent control in the learning material.

## Bug Fixes

None recorded at planning time.

## Performance Question or Hypothesis

Does build time, loading or computation dominate for a short interactive calculation and for a repeated exported call?

## Workload Model

Use fixed program revisions and varying inputs. Include a short call and a batch. Report batch size, warmup and repetitions with each result.

## Environment

Capture CPU, OS, Rust toolchain and flags, target, runtime version and cache state. Missing workload or environment details make the result indeterminate.

## Measures and Thresholds

Measure elapsed time for each stage and exact module bytes. Set a practical comparison threshold before testing a new emitter and report the spread of baseline runs.

## Baseline and Comparison

Use the current Rust-generated Wasm as the compiler baseline. Keep interactive interpreter timings separate and compare identical work within each host.

## Findings and Limitations

The [measurement report](../../../../docs/evaluations/phase-15.md) records the release environment and seven trials per workload. Cold CLI build time exceeded the million-call time for both. Process startup and JavaScript work are part of the declared stages. The first sandbox launch failed at the Git revision query before taking measurements. All rounds of the rerun passed.

## Risk + Rollback

Cache state and startup can dominate small workloads. Discard comparisons with mismatched settings and retain the last reproducible baseline.

## Evidence

- [x] Rerun a pinned workload with independent expected answers. Keep timings only for correct results and provide the command and environment.
- [x] Compare repeated baseline runs to estimate noise. Show a perturbed input changes the output before interpreting speed.

## CI Evidence Notes

The local [raw results](../../../../docs/evaluations/phase-15-baseline.json) are tied to the measured revision. Timings are descriptive. CI checks behavior only.

## Changes Made

- Fixed the [protocol](../../../../docs/tech-direction/wasm-performance.md) in 6034d26. Added the harness and falsification controls in 46c0517.
- Verified the two REPL traces in [lessons 67–68](../../../../docs/learning/phase-15.md), including a wrong word that survives the first input. Recorded [two notes](../../../evidence/ADV-HOSTS-007.json).

## Check for Understanding

1. Predict the stack after `3 4 calculate 4 4 calculate`. Why does a constant body pass only the first call?
2. Trace the warm build and first export invocation through `tests/perf/run.mjs` and `measure.mjs`. Which timers include child-process startup?
3. What kind of reuse could distort startup if every round instantiated the same bytes in one process?
4. Would a 25% smaller median satisfy the decision rule with one overlapping observation? Use `perf.test.mjs` to check.
5. For a page that downloads a prebuilt module once and calls it a million times, which columns would you ignore?
