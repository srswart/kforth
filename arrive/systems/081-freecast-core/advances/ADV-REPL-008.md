---
advance:
  id: "ADV-REPL-008"
  title: "Guide AI word planning and interactive execution in the cockpit"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "core", "synth", "packages"]
  started_at: "2026-12-23T06:41:55.822564+00:00"
  implementation_completed_at: "2026-12-23T06:49:06Z"
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tdd:red-green", "tests:integration", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Develop several independent words in one project. Let the developer decide when to publish each specification, query a model, activate its proposal and save the implementation. Provide a stateful stack to use between these decisions. [Walkthrough](../../../../docs/learning/cockpit.md#plan-and-implement-your-first-word) · [Worked answers](../../../../docs/learning/cockpit-answers.md#plan-and-try-twice)

## Behavior and implementation

The five-field planner renders a root goal in source syntax. On confirmation the project checker validates the new caller and the existing writer checks the base revision before publication. Inconsistent plans, duplicate names and external changes leave the caller intact. A project with dependent open goals can still accept another plan while execution is unavailable.

The terminal shows configured named profiles and the goal's public request fields. An explicit generation uses the existing trust pin, model worker, cancellation and verifier. Review shows the model, body, recorded request-start time, and counts of public examples, withheld examples and laws. The existing solution lock carries these fields across visits. Older interactive records carrying zero for time display “time unrecorded.”

The console preserves the active revision’s working stack and storage across submissions. Forth definitions entered there are scratch definitions. Activation, discard of an active trial, save, plan publication and reopen establish a new revision with fresh state. The side pane shows typed stack entries and a bounded transcript. Compact terminals switch the detail pane into console mode on demand.

## Verification and rollback

The initial integration test failed to compile because the review session had no planning or active revision API. The Rust tests now cover planning, validation, accepted and conflicting writes, generation with another goal pending, a checked trial, rollback of a failed console submission and replay after saving. The terminal replay uses a loopback HTTP fixture with a recorded response, checks the proposal before saving, and drives both wide and compact consoles. In the compact console it resets storage and calls the published word again. An operator’s own profile and actual model output require a separate run.

```sh
cargo test --workspace --locked -- --test-threads=1
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
cargo build --locked --bin kforth
python3 tests/cockpit_terminal.py target/debug/kforth
```

The publication risk is a change to the caller or lock during review. The same compare-before-write path serves planned declarations and edited word bodies. Reverting the UI and review changes restores the previous cockpit. The goals and solution records use the existing formats.

## Check for Understanding

1. In the walkthrough, what is on the stack after `5`, `twice`, `dup`, and a rejected `0 /`? Which submission rolls back?
2. Trace a plan from the confirmation in `src/driver/cockpit.rs` through `Review::plan`. Where does an external caller edit prevent publication? Which artifact exists before any model call?
3. In `src/driver/cockpit/workbench.rs`, why does running a fresh example leave the console’s two tens intact? Which action resets the live session to the trial dictionary?
4. Follow the loopback fixture in `tests/cockpit_terminal.py`. Why does the test read the generating status before waiting for the HTTP request? What result would a successful transport alone leave unverified?
5. A saved proposal shows one checked example, zero laws, and a recorded model ID. Which behavior can you demonstrate by replay? What new case distinguishes doubling from squaring, and what does a missing timestamp allow you to conclude?
