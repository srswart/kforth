---
advance:
  id: "ADV-REPL-010"
  title: "Guide a first word from stack effect to live example"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl"]
  started_at: "2026-12-23T10:12:39.903881+00:00"
  implementation_completed_at: "2026-12-23T10:17:36.759756+00:00"
  review_time_estimate_minutes: 20
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tests:unit", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Help a first-time user turn a word idea into a checked proposal and try it on a stack. The [lesson](../../../../docs/learning/cockpit.md#plan-and-implement-your-first-word) and [worked trace](../../../../docs/learning/cockpit-answers.md#plan-and-try-twice) follow a single word through the cockpit.

## Behavioral change

The planner occupies the main workspace. Its active field stays visible while the guidance scrolls. A learner can choose a stack shape, constrain eligible calls, and enter integer examples in input/output form. Moving between fields retains edits. Saving emits an ordinary goal declaration, so projects and other frontends use the existing checker and assertion grammar.

Configured model profiles are available during planning and when generating an existing goal. A separate screen displays the profile and public fields before submission. Saving a plan works without model configuration. The first short example also populates the isolated comparison editor. Terminal-default text, bold headings, selection markers and reverse video preserve the terminal’s chosen contrast pair.

## Evidence

```sh
cargo test --locked --bin kforth planner::tests
cargo build --locked --bin kforth
python3 tests/cockpit_terminal.py target/debug/kforth
```

The terminal replay uses two configured profile names and one loopback test server. It revisits form fields, corrects an example, selects the second profile, checks the saved goal and exercises comparison and live trial. It also plans a word offline in a compact terminal. The captured terminal styles exercise foreground/background inheritance.

## Check for Understanding

1. Trace `3 -> 6` from the Examples field through `planner.rs` to the saved assertion and the comparison editor. Which part inserts the call to the new word?
2. With `i32 -- i32` and `dup +`, predict the stacks after each instruction on input 3. Why does expecting 9 fail even though the effect matches?
3. What does leaving Allowed words blank permit? How would you constrain the words that a candidate for a two-input sum can call?
4. Follow `Ui::key` from saving the plan to cancelling the request review. Which file changed? What terminal evidence distinguishes reopening the request from sending it?
5. Use Shift-Tab to change the word name. Predict what happens to the next short-example preview. How would renaming affect an explicitly written assertion?
