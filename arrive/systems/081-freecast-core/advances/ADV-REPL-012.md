---
advance:
  id: "ADV-REPL-012"
  title: "Trust several exact model profiles in one session"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl"]
  started_at: "2026-12-23T13:33:40.136564+00:00"
  implementation_completed_at: "2026-12-23T13:34:51.229290+00:00"
  review_time_estimate_minutes: 10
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

Switch among explicitly approved model profiles within a single cockpit or REPL process. [Runnable lesson](../../../../docs/learning/terminal-projects.md#trust-two-models-in-one-session).

## Behavior and evidence

The native provider checks an external newline-separated list for the exact protocol, URL, model ID and key variable of the current operation. Single-entry values still match. Setup presents the reviewed generation entries in a single shell export. The cockpit replay sends the same pending goal to two loopback models, discards the first proposal, activates the second and inspects the saved origin. The model tests cover independent listing and generation URLs and a request whose fields come from different entries.

```sh
cargo test --locked --test model
cargo build --locked --bin kforth
python3 tests/model_setup.py target/debug/kforth
python3 tests/cockpit_terminal.py target/debug/kforth
```

## Check for Understanding

1. Follow the active profile through `Client::check_pin`. Which four fields must match on the same line?
2. A listing URL appears on one line and the desired model ID on another. Predict the diagnostic from `inspect --check-access`.
3. Both fixture models return `dup +`. What stack does the second proposal produce on input 5, and what evidence distinguishes the two dispatches?
4. After a second shell export removes a profile, which cockpit process must you launch to use the revised list?
