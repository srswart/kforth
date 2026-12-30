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

The terminal replay uses seven configured profile names and one loopback test server. It revisits form fields, corrects an example, selects the second profile, checks the saved goal and exercises comparison and live trial. It also plans a word offline in a compact terminal. A 44×12 viewport exercises a click after scrolling the choices, changing model after paging the request, and reloading profiles after creating the configuration file. The captured terminal styles exercise foreground/background inheritance.

## Check for Understanding

1. Trace `3 -> 6` through the planner to the saved assertion and comparison. Predict the stack after each instruction of `dup +`. How would expecting 9 change the verdict?
2. In a 44×12 terminal the picker shows four profiles at a time. Which profile does clicking the fourth row select after scrolling down three rows? Trace the offset through `Ui::mouse`.
3. After Page Down on a long public request, how can you select another model? Which part of `Ui::draw` keeps the control visible?
4. Starting with a saved goal, follow `g`, a click, Enter and Esc through `Ui::key`. Which screen is visible? What terminal evidence distinguishes reopening the request from sending it?
5. A learner sees **Plan only** and no models. Where can they add a profile, how can they reload it, and what happens to the pending goal?
