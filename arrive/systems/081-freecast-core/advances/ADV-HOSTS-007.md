---
advance:
  id: "ADV-HOSTS-007"
  title: "Establish a reproducible performance baseline"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "core", "web"]
  started_at: "2026-12-18T15:53:09.930960616+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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
  status: planned
---

## Objective

[Phase 15](../../../../docs/roadmap.md#phase-15) · [Build and host contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) · Follows [ADV-HOSTS-006](ADV-HOSTS-006.md)

Identify where time and space go when compiling, loading and executing a kforth program.

## Outcome

A repeatable run reports build latency, artifact bytes, startup and steady-state work separately. A faster but incorrect program cannot win a comparison.

## Planned Work

- [ ] Confirm the working branch for ADV-HOSTS-007.
- [ ] Select portable examples with known results and supply several input sizes at run time. Include an arithmetic kernel suitable for a direct emitter.
- [ ] Measure cold and warm builds separately. Record binaries, build settings, browser or engine versions and raw observations.
- [ ] Explain how a compiler can fold a constant benchmark. Include an input-dependent control in the learning material.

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

No performance claim is made at planning time. Record variability, invalid trials, missing measurements and the limits of each comparison.

## Risk + Rollback

Cache state and startup can dominate small workloads. Discard comparisons with mismatched settings and retain the last reproducible baseline.

## Evidence

- [ ] Rerun a pinned workload with independent expected answers. Keep timings only for correct results and provide the command and environment.
- [ ] Compare repeated baseline runs to estimate noise. Show a perturbed input changes the output before interpreting speed.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. Which measurements include compilation, module instantiation or repeated calls?
2. How can a fixed constant return the correct result without measuring the intended arithmetic?
3. If a second build reuses its dependencies, which measurements can you still compare to another cold build?
4. How would you decide whether a small difference in execution time is distinguishable from run-to-run variation?
