---
advance:
  id: "ADV-HOSTS-012"
  title: "Measure the full backend and document the target decision"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-20T06:22:57Z
  review_time_estimate_minutes: 100
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 55
  risk_flags: []
  evidence: [tests:unit, tests:integration, tests:e2e, docs:updated]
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/wasm-performance.md) · Follows [ADV-HOSTS-011](ADV-HOSTS-011.md)

Reassess the Phase 15 experiment after semantic coverage is complete and record whether direct emission is ready for wider use.

## Outcome

Use direct emission for the Phase 17 in-browser compiler. Keep the native default, the explicit Rust-backed `wasm` and the explicit `wasm-direct` targets. The [report and decision](../../../../docs/evaluations/phase-16-performance.md) compare each clock separately.

## Work Completed

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Reproduce the frozen Phase 15 workload in `tests/perf` and preregister separate branch, managed-storage and output cases with independent answers.
- [x] Record raw samples, tool versions, digests and correctness results under `docs/evaluations`. Document supported targets and keep a default change subject to a separate decision.

## Bug Fixes

No production behavior changed. The Phase 16 reporter rejects an incomplete run, an altered pair order, inconsistent artifacts or missing verification counts.

## Performance Question or Hypothesis

Does direct compilation still reduce time to first correct result once the portable language and helper set are complete? Are any improvements visible after compilation?

## Workload Model

The [preregistration](../../../../docs/tech-direction/wasm-performance.md#phase-16--preregistered-comparison) at `e6fbf67` preserved the Phase 15 arithmetic sources, inputs, warmup, million-call loop and REPL trials. Four new workloads exercise guarded division, owned bytes, persistent cells and output. Start with a fresh instance for each measured module. Retain the cells across first call, warmup and batch. Check exact bytes, traps, state and recovery outside the timers.

## Environment

The [raw run](../../../../docs/evaluations/phase-16-comparison.json) at `223ffab` records the locked release CLI, sources, inputs and module hashes. One quiet shared Linux x64 host ran Rust 1.100.1 and Node 24.22.3 on an AMD EPYC 9V74 with no extra flags. Each workload had seven serialized rounds, Rust first in round zero and alternating thereafter. Preflight used separate builds. A warm build reused the cold directory. OS caches remained in place.

## Measures and Thresholds

Use medians and full ranges. Require a median change of at least 20% relative to Rust and disjoint ranges on unrounded timings. Compare exact module bytes separately. Building includes CLI launch and disk I/O. Startup includes module compilation, instantiation and the first call in a new Node process, excluding process launch, file reads and input preparation. Add clocks within a sample to estimate first-result cost.

## Baseline and Comparison

The same release compiler produced both routes. Original math and numbers binaries matched the four historical hashes. The [Phase 15 baseline](../../../../docs/evaluations/phase-15.md) is unchanged. Terminal timings and the [interactive and browser parity evidence](../../../../docs/evaluations/phase-16.md) remain separate from the Node measurements.

## Findings and Limitations

All six cold and warm first-result comparisons favored direct emission. Every direct module was smaller. Startup ranges overlapped in all six comparisons. The buffer and output batches cleared the rule. Math had a slower direct median with overlapping ranges. The [report](../../../../docs/evaluations/phase-16-performance.md) retains the outliers and explains the limits of the comparison. The Node timings leave compiler download, editor integration, larger projects and phone measurements open. Five work-limit traps and four subsequent reads still differ across the two compiled routes.

## Risk + Rollback

Only accept a complete run after all gates pass. If provenance or checks fail, rerun both targets from the pinned revision. Withdraw the recommendation if necessary. CLI defaults and the previous reports are unchanged.

## Evidence

- [x] The [measurements](../../../../docs/evaluations/phase-16-performance.md) cover 42 pairs, 84 cold and 84 warm builds, and 92,400,084 verified first, warmup and measured return values. No measured rounds were discarded.
- [x] All 12 preflight constant substitutions failed. Traps, rollback and clean retries passed. Eight corruptions of the saved comparison were rejected. See [five CFUNotes](../../../evidence/ADV-HOSTS-012.json).

## CI Evidence Notes

Local checks through `b39b67a` passed formatting, Clippy across all targets with warnings denied, `cargo test --workspace --locked` (216 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (7 checks). After timing, `python3 -u tests/hosts.py` passed 309 checks and `python3 -u tests/browser.py` passed 110. The [workflow](../../../../.github/workflows/kforth.yml) exercises correctness without gating on wall-clock speed. This local advance has no remote CI run.

## Changes Made

- `e6fbf67` froze the expanded protocol. `223ffab` added [workload checks](../../../../tests/perf/workloads.mjs), [pair validation](../../../../tests/perf/protocol.mjs) and `--full` in the [runner](../../../../tests/perf/run.mjs).
- `6518800` archived the measurements and added replay controls. `b39b67a` published the target decision, updated the roadmap and added [Lesson 82](../../../../docs/learning/phase-16.md#82--which-clock-matters). T40 through W40 include a live state trace, a range counterexample and two repairs or implementations verified against wrong answers on both routes.

## Check for Understanding

1. Predict `calculate(3,4)` and `calculate(4,4)`. Why can a broken zero-divisor implementation pass every timed `signed-pair` input? Where does the harness catch it?
2. Trace `alias(1)` followed by a restarted input table of 1, 0, −1, 0. Why does `measureUnary` pass a prior count of 1 to the warmup verifier?
3. What must happen to both output getters after `scalar(55296)` traps? Which observation could a zero-length byte copy miss?
4. Which clocks belong in the cold first-result estimate for one module? Why does `estimates` run before the median calculation?
5. Why does the 31% lower direct cells batch median fail the rule? How could rounding the math instantiation times change a decision?
6. A phone has cached the application but the user just edited a word. Which clocks matter, and what additional browser costs must be measured before changing a default?
