---
advance:
  id: "ADV-HOSTS-006"
  title: "Evaluate a small model on held-out kforth tasks"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-18T15:53:09.881203144+00:00"
  implementation_completed_at: 2026-12-19T08:31:35.130763409Z
  review_time_estimate_minutes: 67
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 35
  risk_flags: []
  evidence: [tests:e2e, evaluation:quality, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [quality]
  work_products: []
  practices:
    quality_protocol:
      status: applied
  status: complete
---

## Objective

[Phase 14](../../../../docs/roadmap.md#phase-14) · [Evaluation guidance](../../../../docs/learning/checks.md#a-future-small-model-trial) · Follows [ADV-HOSTS-005](ADV-HOSTS-005.md)

Find out which kforth tasks a small language model can solve unaided and which benefit from compiler feedback.

## Outcome

A reproducible report separates prediction, diagnosis, repair and code generation. A reader can trace failures to evidence while the held-out tasks remain private.

## Planned Work

- [x] Confirm the working branch for ADV-HOSTS-006.
- [x] Freeze the teaching set and evaluation protocol before running the trial. Choose and identify a small model and document how prompts are delivered.
- [x] Create unseen task compositions and independent checks. Run paired trials under the declared feedback policy and retain a private record for replay.
- [x] Publish aggregate results with denominators and representative failure categories. Use separate public examples to teach the findings.

## Bug Fixes

None recorded.

## Quality Risks

Watch for overlap with public solutions, ambiguous tasks, missing responses and accidental hints in diagnostics.

## Test Scope and Method

See the [fixed protocol](../../../../docs/tech-direction/model-evaluation.md) and [settings](../../../../tests/evaluation/protocol.json). The local trial used Qwen3-0.6B Q4_K_M, greedy decoding, a 128-token allowance and kforth v0.12.0 at f5e5979. Each review and checker attempt starts from the first response. The checker can only see a candidate definition.

## Coverage

Twelve tasks in each of four skills included valid ownership operations and rejected copies and loans. Twenty-four reference definitions passed 69 probes. Private files remain outside the repository. The 17 public controls are independent.

## Findings and Disposition

The [report](../../../../docs/evaluations/phase-14.md) gives all denominators. First answers and unaided reviews each solved 3/48. The checker-assisted attempts solved 1/24 code tasks. No responses were excluded. Nine truncated responses counted as returned. The observed wrong stacks and missed loans motivated the worked traces and control comparisons in [lessons 59–62](../../../../docs/learning/phase-14.md).

## Residual Risk

A small sample or a single model cannot establish general learnability. Limit conclusions to the tested conditions.

## Risk + Rollback

Leaked answers can inflate apparent transfer. Quarantine affected runs, replace exposed items and record which results were withdrawn.

## Evidence

- [x] Report correct attempts and totals by skill for first answers and retries. Separate successful compilation from correct behavior.
- [x] Reproduce the tally from saved responses. Show the effect of one compiler-assisted repair without using a hidden expected answer as feedback.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work`, 1379224 fixed the protocol and model settings before collection. Three draft compositions were revised during the overlap check. The public material stayed at 112 prompts. The freeze manifest pins the code, model settings, controls, teaching prompts, private set and Wasm binary.
- All 120 completions were captured locally and replayed byte for byte without model access. An independent tally checked task IDs, pair counts, denominators and digests. The first code attempts passed checking 3/24 times and behavior 0/24 times. One rejected copy remained in the unaided review and became a valid clone after checker feedback, passing all three private tests.
- Review the protocol, aggregate results, worked examples and private replay separately. The public report publishes only group counts and digests. No model weights, individual responses or hidden test data were added to Git. This experiment warrants testing a stronger model under the same constraints before drawing language-wide conclusions.

## Check for Understanding

1. Which model and interpreter files does the freeze identify, and what would a replay need if the package registry changed?
2. How many of the 24 first code responses passed the checker, and why did none earn behavioral credit?
3. How would dropping the three truncated writing responses change the denominator, and why does the protocol retain them?
4. Why does replacing drop by dup in the borrowed-image example still give a loan conflict?
5. What changed between the unaided and checker-assisted versions of the successful repair, and what remains uncertain?
