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
  reviewability_score: 110
  risk_flags: []
  evidence: ["automation:controls", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [quality, performance]
  work_products: [test_automation, performance_harness]
  practices:
    automation_control_validation:
      status: applied
    quality_protocol:
      status: applied
    performance_measurement_integrity:
      status: applied
    performance_protocol:
      status: applied
  status: in_progress
---

## Objective

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-HOSTS-018](ADV-HOSTS-018.md).

Report the frozen quality and performance comparison and record whether to proceed to 20E.

## Outcome

Recompute all condition and model counts offline. Verify 29 correct with one wrong among 30 accepted clears the proposed rule while two wrong among 31 does not.

## Work

- [x] Inspected `docs/evaluations` and the relevant CFUNotes on the working branch.
- [x] Registered the pilot settings and checked the scoring controls.
- [x] Retained every local trial privately and published counts, timings, costs and limitations. Held host work pending the formal decision.
- [x] Verified the worked trace, counterexample and exercise. Updated the questions and checked CFUNote anchors.

- [ ] Obtain approval for data disclosure and spending. Collect and replay all 480 fresh runs with the registered hosted primary and record the formal decision.

## Bug Fixes

An incorrect unscorable fixture changed only its verdict. Requiring a matching accepted event prevents a malformed trace from being mistaken for an absent oracle observation.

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

Hold Phase 20E. The primary comparison remains indeterminate. Local hybrids solved 24/48 with 5/29 false acceptances. The 144 hosted cells remain unobserved.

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

Enumeration took 0.199 ms median and 0.543 ms p95 on 29 complete traversals. Model calls took seconds. The linked report separates early exits and records concurrent workload limits.

## Risk + Rollback

Choosing a winner after the trial biases the decision. Withdraw the decision and mark incomplete, leaked or irreproducible trials indeterminate.

## Evidence

- [x] `python3 -m unittest discover -s tests/synthesis` passed 14 controls. Offline report regeneration produced identical bytes. The synthetic hosted test exercised the decision rule without a network call.
- [x] Verified [Lesson 139](../../../../docs/learning/phase-20d.md#139--which-denominator-changes-the-decision) and the [pilot evidence](../../../../docs/evaluations/phase-20d.md).
- [x] Checked the [CFUNote evidence](../../../evidence/ADV-HOSTS-019.json) and question links.

## CI Evidence Notes

Local validation passed strict Clippy, 391 workspace tests, 14 research controls and six installer tests. Live provider access was untested. The combined change scored 110 at `94c72d8` relative to `4de48b8`. Review the focused commits below separately. The shared gate, prompt boundary and replay protocol must agree across these changes. The [report](../../../../docs/evaluations/phase-20d.md) records the limitations.

## Changes Made

`1c10cdc` and `f80d95c` add independent aggregation and the risk rule. `072b67c` and `33fd69e` test a separately authorized hosted matrix with a shared budget. The local pilot warrants a hold. Human review and the primary hosted condition remain outstanding.

## Check for Understanding

1. How many false acceptances can 30 accepted bodies contain before exceeding the 5% limit?
2. Why does a goal with no accepted body count toward the solved denominator only?
3. How would you distinguish a missing oracle verdict from a rejection mislabeled as an acceptance in `aggregate`?
4. Why do the identical A and D winners leave five wrong bodies even if repair improves?
5. Which formal inputs, budget checks and replay evidence must exist before a primary D score can authorize host work?
