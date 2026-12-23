---
advance:
  id: "ADV-REPL-011"
  title: "Discover and configure project model profiles"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl"]
  started_at: "2026-12-23T10:41:58.070322+00:00"
  implementation_completed_at: "2026-12-23T10:50:32.762550+00:00"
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

Set up an existing or new project from the cockpit or CLI, and explain what a profile supplies before a word is sent for generation. [Guided exercise](../../../../docs/learning/terminal-projects.md#set-up-project-models) · [Worked answer](../../../../docs/learning/cockpit-answers.md#add-a-model-without-generating-a-word)

## Implementation

F2 and `kforth model setup` share the provider menu, editable model and profile names, review, and config writer. Local discovery uses bounded anonymous loopback requests to LM Studio’s inventory and compatible listing. Hosted key status is local. Explicit account lookups bind the key variable to the provider’s built-in HTTPS catalog URL. Project generation continues to require its separate external pin.

The writer appends named tables, checks the existing revision and stages changes in the destination directory. Bulk setup preserves existing names. Individual additions report collisions. Native init seeds hosted presets from the launching environment and preserves an existing configuration file.

## Evidence

```sh
cargo test --locked --test model --test cockpit -- --test-threads=1
cargo build --locked --bin kforth
python3 tests/model_setup.py target/debug/kforth
python3 tests/cockpit_terminal.py target/debug/kforth
```

The catalog fixture covers a loaded instance alias, a downloaded model and an embedding. Both setup replays use synthetic profile data. The cockpit replay creates a named profile from an empty picker and resumes review of the pending word.

## Check for Understanding

1. The native inventory includes a downloaded model with zero loaded instances. Its compatible listing is empty. Which row does `catalog.rs` construct, and when should the learner load the model?
2. Trace the model ID and the short profile name from the wizard preview into a saved table. Which name goes to the provider?
3. Given a set OpenAI key and missing Anthropic key, predict which hosted entries native init writes. Which user action actually tests catalog access?
4. A project already has an `openai` table with a different endpoint. Predict what bulk setup changes and explain which value authorizes a later generation request.
5. A learner adds a profile from the picker while planning `twice`. Predict the file and stack state after preview, after saving, and after selecting the profile.
