---
advance:
  id: "ADV-REPL-009"
  title: "Frame, resize and scroll cockpit panels"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "core"]
  started_at: "2026-12-23T07:33:25.205103+00:00"
  implementation_completed_at: "2026-12-23T07:38:27Z"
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

Keep the selected word and its evidence in view while browsing the vocabulary, reading a long declaration or inspecting the live stack. [Panel exercise](../../../../docs/learning/cockpit.md#arrange-and-scroll-the-cockpit) · [Worked observation](../../../../docs/learning/cockpit-answers.md#scroll-a-word-list-during-review)

## Implementation

The native frontend uses Crossterm. Its renderer and input handler share panel geometry in terminal columns. A vertical divider occupies one column shared by its neighbors. Drag or keyboard resizing protects the remaining panels' minimum widths. The status bar labels the saved or trial revision and reports the focused pane’s visible range. Compact layouts reuse the same logical pane identities and independent offsets.

The wheel moves a viewport. Selecting a row changes the inspected word. During editing, a wheel over Words can scroll its list, but a click cannot change which goal a pending confirmation addresses. Terminal teardown releases mouse capture alongside bracketed paste and the alternate screen.

## Verification

The geometry tests exercise clamping at both ends, keyboard resizing, size thresholds and recovery of prior proportions. The POSIX pseudo-terminal replay sends real SGR wheel, press, drag and release events. It checks the displayed borders after resizing each divider, scroll positions in each pane, and mouse release when quitting. The same run covers the existing plan, model proposal, trial, save and narrow console flow.

```sh
cargo test --locked --bin kforth panels::tests
cargo build --locked --bin kforth
python3 tests/cockpit_terminal.py target/debug/kforth
```

## Check for Understanding

1. In the ten-row replay viewport, what range follows one downward wheel event and one Page Down? Which operation changes the selected word?
2. Trace a click on a scrolled word list through `Ui::mouse`. How are the header, border and first visible row reflected in the selected index?
3. A developer types a model profile, then wheels over Words. Where does the text go and which goal receives the request if the user confirms?
4. In `panels.rs`, follow the console divider from 120 columns through a compact layout and back. Which state determines its restored position?
5. A long project path hides a generation indicator during the terminal replay. Which part of the header needs priority when drawing into a fixed number of columns?
