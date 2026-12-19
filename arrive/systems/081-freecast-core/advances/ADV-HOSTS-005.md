---
advance:
  id: "ADV-HOSTS-005"
  title: "Verify a scoring harness against known kforth answers"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-18T15:53:09.831571583+00:00"
  implementation_completed_at: 2026-12-19T08:25:09.136220518Z
  review_time_estimate_minutes: 90
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 51
  risk_flags: []
  evidence: [tests:unit, tests:integration, automation:controls, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [quality]
  work_products: [test_automation]
  practices:
    automation_control_validation:
      status: applied
  status: complete
---

## Objective

[Phase 14](../../../../docs/roadmap.md#phase-14) · [Evaluation guidance](../../../../docs/learning/checks.md#a-future-small-model-trial) · Follows [ADV-WEB-013](ADV-WEB-013.md)

Score a candidate program against independent checks and explain the first incorrect result.

## Behavioral Change

The harness distinguishes a syntax error, an ownership rejection, a runtime failure and a well-typed program that produces the wrong answer.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-HOSTS-005.
- [x] Define records for prompts, responses, reference outcomes and probes. Keep answers and hidden probes outside model inputs.
- [x] Run generated code in a fresh isolated session with bounded time, output and memory and no access to external resources. Score stack, text and diagnostics separately.
- [x] Use only public teaching examples to demonstrate the scorer and explain why passing the checker is insufficient.

## Bug Fixes

None recorded.

## Automation Design and Oracle

Use independent expected stacks, output bytes and error categories. Accept equivalent programs. Check extra cells as well as the top value.

## Test Data and Environment

Start with synthetic public controls from the learning guide. Pin the kforth revision and runner limits. Reset the dictionary and stacks for each candidate.

## Control Validation

Pair correct and deliberately broken samples. Include a wrong answer that compiles and a case where a rejected submission must leave prior state intact.

## Stability and Operations

Keep one replay command with recorded inputs and outcomes. Treat harness faults separately from model mistakes. The hosts component owns the checks.

## Risk + Rollback

An incorrect scorer can reward a wrong program. Stop scoring on any failed control and mark affected runs invalid until replayed.

## Evidence

- [x] Show that a known answer passes and a well-typed operand reversal fails on asymmetric inputs. Preserve the first failing probe.
- [x] Repeat in a new session and reverse the candidate order. Require identical scores, including a diagnostic task and a timeout.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work`, 0509d9c added the scorer, 17 public controls and independent expected outcomes. Run `python tests/evaluation/score.py` for the complete replay. Each sample gave the expected score in both orders twice. At probe 2 the reversed program left [77,16] in place of [77,-16]. Separate tests verified the rejected edit preserved 77 and the stored 4 with zero output.
- The four test methods at b66d767 exercise isolation, budgets, incorrect keys, retry pairing and incomplete evidence. Reducing fuel to ten units made the controls stop the run. Wasmtime 36.0.0 ran the import-free v0.12.0 binary built from f5e5979. The public set uses T1, D9, R1, W25 arithmetic and R12 from the learning guide.
- Review the control records and Wasm boundary first, then the private replay pipeline and the two worked examples in lessons 59–60. Keep broken controls in the replay so a change to the checker cannot silently inflate a model score.

## Check for Understanding

1. Which stack should the second gap probe produce, including its caller prefix?
2. Why can the two arithmetic programs agree on the first probe but disagree on the second?
3. How could terminal output hide a wrong stack when a word emits a line feed?
4. How can the scoring host stop an endless loop before kforth reaches its own limit?
5. Why would a diagnostic from a private probe leak information even without the expected answer?
