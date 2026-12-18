---
advance:
  id: "ADV-CORE-005"
  title: "Record the agreed kforth roadmap through Phase 9"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core"]
  started_at: "2026-12-18T06:01:14.740210383+00:00"
  implementation_completed_at: 2026-12-18T06:02:55.604348210Z
  review_time_estimate_minutes: 26
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 9
  risk_flags: []
  evidence: [docs:updated, enablement:artifact, tests:integration]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: enablement
  facets: [software]
  work_products: [documentation]
  status: complete
---

## Objective

Preserve the agreed phase sequence in version control so contributors can find the next objective even when all scheduled advances are complete.

## Outcome

The [roadmap](../../../../docs/roadmap.md) records the eight objectives supplied by the project owner. The [Phase 6 record](../../../../docs/tech-direction/phase-6.md) separates shipped vocabulary from open design questions. The project brief, solution intent, contributor instructions and ARRIVE plan point to the roadmap.

## Planned Work

- [x] Confirm the work branch and compare the saved plan with the original objectives.
- [x] Record the sequence and identify the next phase.
- [x] Verify the objectives, internal links, plan and learning material.

## Bug Fixes

Removed the obsolete claim that the order of later phases was open. Language behavior is unchanged.

## Risk + Rollback

Marking a future objective complete could lead a learner to try unsupported syntax. Keep completion tied to implemented advances. The documentation and its links can be reverted together.

## Evidence

- Checked all eight phase names, objectives and statuses against the supplied outline. Compared the plan with `43e085d` and verified that all 31 prior advance entries were unchanged.
- All 17 tests in `cargo test --locked --test repl` passed. In the terminal, `5 sample over` copied 5 and `sample 5 over` rejected the attempted image copy. The [timer exercise](../../../../docs/learning/phase-6b.md#11-can-a-comparison-control-a-light) left `[ 2, 5, 255 ]`.
- Verified internal links and the [CFUNote](../../../evidence/ADV-CORE-005.json) attached to the roadmap link in `AGENTS.md`.

## CI Evidence Notes

Verified locally. No remote CI run. Questions were written manually because this ARRIVE build has automatic CFU generation disabled. Attestation was skipped because the checkout has no ARRIVE lock.

## Changes Made

### 2026-12-18

- Linked the roadmap to the project documents and aligned the titles of the two completed Phase 6 stages.

## Check for Understanding

1. Why did `arrive plan show` report zero remaining items after 6B? Where can you find the next phase and its objective?
2. Both `5 sample over` and `sample 5 over` reach the same stack height before `over`. Which one succeeds and what does the checker inspect?
3. Predict the stack after `125 60 /mod swap dup brightness` using the definition in lesson 11. How does 6B select a brightness without branching?
4. For 6C, consider two paths that both leave an image but only one leaves an active loan on it. What would a checker need to establish before allowing a mutable borrow?
5. Which phase would track an owner moved to the return stack? Which phase introduces managed buffers?
