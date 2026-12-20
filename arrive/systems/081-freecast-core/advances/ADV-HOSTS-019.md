---
advance:
  id: "ADV-HOSTS-019"
  title: "Measure synthesis quality and decide on host integration"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "synth", "core"]
  started_at: "2026-12-20T18:22:25Z"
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
  mode: evaluation
  facets: [quality, performance]
  work_products: [test_automation, performance_harness]
  status: planned
---

## Objective

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-HOSTS-018](ADV-HOSTS-018.md).

Report the frozen quality and performance comparison and record whether to proceed to 20E.

## Outcome

Recompute all condition and model counts offline. Verify 29 correct with one wrong among 30 accepted clears the proposed rule while two wrong among 31 does not.

## Planned Work

- [ ] Inspect `docs/evaluations` and the relevant CFUNotes on the working branch.
- [ ] Register the protocol and verify the hand-scored controls before collecting results.
- [ ] Retain every trial under the evidence policy. Publish aggregate counts, denominators, limits, environment, timing distributions, token costs and a signed-off go or hold disposition before host work.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Automation Design and Oracle

Recompute the decision independently from accepted and oracle-correct counts.

## Test Data and Environment

Use the frozen manifest in isolated trial storage and synthetic public controls.

## Control Validation

Verify decisions on both sides of the risk threshold and an undefined denominator before interpreting real results.

## Stability and Operations

Repeat from clean state and compare ordered results. Preserve the input revision and first divergent observation for the host suite owner.

## Quality Risks

Thin goals, leakage, vacuous laws and missing answers can inflate apparent success.

## Test Scope and Method

Freeze the four conditions and a single primary D model before collection. Score winners against human oracles after gate selection.

## Coverage

Report each 16-goal group, all 48 goals, each model and every condition including the shared enumeration baseline.

## Findings and Disposition

Record a go or hold from the preregistered rule. Missing data, leakage or a failed replay makes the result indeterminate.

## Residual Risk

One goal moves the overall solved rate by about two percentage points. Future provider versions may behave differently.

## Performance Question or Hypothesis

Can a full in-process gate traversal finish in under 10 ms on the frozen workload?

## Workload Model

Measure each candidate by last stage reached and each goal by condition, including search failures and repair attempts.

## Environment

Record CPU, OS, Rust, kforth revision, Wasm engine, model identity and date, prompt digest, seeds and warmup policy.

## Measures and Thresholds

Report median and tail gate times, proposer times, tokens and attempts. Use the frozen solved and false-accept thresholds for the quality decision.

## Baseline and Comparison

Pair enumeration alone with single-shot, repair and hybrid runs on identical goals. Separate CLI process startup from in-process timings.

## Findings and Limitations

Publish raw counts and denominators. Distinguish provider delay, early rejection and full verification. Treat absent timing provenance as indeterminate.

## Risk + Rollback

Choosing a winner after the trial biases the decision. Withdraw the decision and mark incomplete, leaked or irreproducible trials indeterminate.

## Evidence

- [ ] Attach the redacted manifest, replay comparison, measurements and published decision.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What is the false-accept rate for two wrong among 31 accepted?
2. Where should the report separate model time from gate time?
3. Why does zero accepted fail to justify proceeding?
4. How would one additional correct answer affect a group of 16 versus all 48?
