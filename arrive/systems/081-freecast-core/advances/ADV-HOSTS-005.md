---
advance:
  id: "ADV-HOSTS-005"
  title: "Verify a scoring harness against known kforth answers"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-18T15:53:09.831571583+00:00"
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
  mode: implementation
  facets: [quality]
  work_products: [test_automation]
  status: planned
---

## Objective

[Phase 14](../../../../docs/roadmap.md#phase-14) · [Evaluation guidance](../../../../docs/learning/checks.md#a-future-small-model-trial) · Follows [ADV-WEB-013](ADV-WEB-013.md)

Score a candidate program against independent checks and explain the first incorrect result.

## Behavioral Change

The harness distinguishes a syntax error, an ownership rejection, a runtime failure and a well-typed program that produces the wrong answer.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-HOSTS-005.
- [ ] Define records for prompts, responses, reference outcomes and probes. Keep answers and hidden probes outside model inputs.
- [ ] Run generated code in a fresh isolated session with bounded time, output and memory and no access to external resources. Score stack, text and diagnostics separately.
- [ ] Use only public teaching examples to demonstrate the scorer and explain why passing the checker is insufficient.

## Bug Fixes

None recorded at planning time.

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

- [ ] Show that a known answer passes and a well-typed operand reversal fails on asymmetric inputs. Preserve the first failing probe.
- [ ] Repeat in a new session and reverse the candidate order. Require identical scores, including a diagnostic task and a timeout.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. If two candidates both type-check but leave 13 and 11, what information identifies the correct one?
2. Which fields must be kept out of the request that goes to the model?
3. Why would a single test with equal operands accept some incorrect subtraction programs?
4. How should the scorer distinguish an expected borrow error from a crash or a timeout?
