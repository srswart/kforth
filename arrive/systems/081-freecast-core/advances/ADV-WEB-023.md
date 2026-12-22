---
advance:
  id: "ADV-WEB-023"
  title: "Connect four live Foundations notebooks to the bowling lab"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web"]
  started_at: "2026-12-22T13:52:10.087491+00:00"
  implementation_completed_at: "2026-12-22T13:56:30.703445+00:00"
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Give newcomers a short path into the existing bowling lab. Each lesson introduces one skill, asks for a prediction, and checks an independent repair. [Learning path](../../../../docs/learning/foundations.md) · [Answers and replay](../../../../docs/learning/foundations-answers.md)

## Behavioral change and evidence

The overview links four independent lessons and the original capstone. Direct links and browser history select a lesson. The course uses the existing browser engine, starts each experiment fresh, and keeps the open page’s edits while moving between lessons. A challenge earns its checkmark only after its assertions pass. Editing its body clears the mark.

The offline and served replays check the eight explorations and all four challenge counterexamples and repairs, exercise navigation through the overview, and call the capstone export. The original offline capstone and download controls run separately. The language and its targets have the same word semantics as before. A newcomer usability study remains open.

## Risk and rollback

Links could strand a learner inside a lesson or leave a pass attached to an edited body. Replay a completed challenge, navigate Back, edit its source and inspect the overview. The existing notebook entry still opens the original bowling lab.

## Check for Understanding

1. Why does exact payment pass with either subtraction order in the first exercise in `web/lessons.js`? Which other input distinguishes them?
2. Follow the receipt number 99 through both calls to explain how the price can change while the prefix survives.
3. For the fee threshold, give the two distinct answers at 12. Which check will catch the same mistake at a new threshold?
4. Why does borrowing the ticket label exclusively allow stamping and returning its owner? Which word consumes the loan?
5. Trace a successful assertion through `web/learning-path.js`. Which user action clears the index checkmark and which navigation preserves the edited body?
