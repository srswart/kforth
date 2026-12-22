---
advance:
  id: "ADV-RUNTIME-013"
  title: "Preserve worker cancellation independently of step charging"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "backend", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.181084+00:00"
  implementation_completed_at: "2026-12-22T05:46:17.883446+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

A worker can stop and release its owners when instruction counting is disabled.

Depends on [ADV-HOSTS-022](ADV-HOSTS-022.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

Separated submission lifetime and cancellation from step charging. Bounded task commands still tick at each original instruction. A test-only poll-only build checks back-edges, calls, execution tokens and spawn. The native worker carries the submission into its thread. The inline guard restores the parent on return and unwind.

## Acceptance and evidence

The synchronized two-permit fixture proves worker entry, retained sibling failure, owner and permit release and successful reuse. Zero permits exercise inline return and nested submission cleanup. Compiled Rust-native and direct controls retain the division fault. Removing only the loop poll makes the subprocess time out. [Results, commands and raw observations](../../../../docs/evaluations/budget-controls.md) · [Exercise and answers](../../../../docs/learning/budget-policy.md)

## Risk and rollback

Public entry points retain per-instruction charging. The missing-poll mutant and owned-value witness guard against accepting a fast exit that leaves a worker running.

## Check for Understanding

1. In `tests/bench/cancellation.kf`, predict both stacks just after the first false `UNTIL` and identify the String owner.
2. Follow the sibling error through `join`, job drop and `poll_cancelled` in `src/runtime/tasks.rs`. Who sets the flag and who waits for release?
3. With zero permits and 99,999 remaining steps, what should the parent see after a child calls `begin`? What happens if the child runs without the restoration guard?
4. Locate the generated loop mutation in `tests/bench/cancellation.rs`. Which executable behavior distinguishes a missing poll from a sibling fault?
5. Suppose the loop body calls another word through an execution token. Where does `TaskChecks` add a checkpoint and how would you show it consumes no steps?
