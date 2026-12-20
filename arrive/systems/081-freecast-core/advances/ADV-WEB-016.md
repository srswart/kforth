---
advance:
  id: "ADV-WEB-016"
  title: "Connect editor revisions to compile diagnostics"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "syntax"]
  started_at: "2026-12-19T13:08:22Z"
  implementation_completed_at: 2026-12-20T08:27:44Z
  review_time_estimate_minutes: 88
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 48
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/repl-contract.md#browser-compiler) · Follows [ADV-WEB-015](ADV-WEB-015.md)

Let a learner compile the active project, identify a failing file and correct it without losing the current session.

## Behavioral Change

A separate Compile action reports progress, exact root or library locations and the revision that produced a result.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Exercise unsaved edits in `web/editor.js`, including an emoji before an error and a related loan location in another line.
- [x] Assign one revision to root and attachments through `web/app.js` and `web/compiler.js`. Link errors to their source and invalidate the previous result on edit, reset or project change.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A slow reply could label newer source as valid. Discard obsolete requests and leave existing Run and console actions available.

## Evidence

- [x] Build a valid program, introduce an error in a library, navigate to the highlighted source and recover on editing. Check keyboard access and narrow layouts.
- [x] Complete two builds in reverse order. Confirm an outdated success cannot enable execution or download after an edit.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local checks through `ad2ec5d` passed `python3 tests/browser.py` (114 passes, including offline comparison with all 59 portable CLI builds), `node --check` for each web module, `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (218 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (7 tests). The [focused check](../../../../tests/compile_editor.py) runs independently with `python3 tests/compile_editor.py`. No remote CI run was requested.

## Changes Made

- `db03c40` extracted project inputs and shared UTF-8 file decoding. The original 111 browser checks passed. At `fa699f3` the focused test failed with `missing Compile action`.
- `89c545a` connected the [editor](../../../../web/editor.js) to the [compiler controller](../../../../web/compiler.js) and [playground](../../../../web/app.js). A build covers the unsaved caller and all attachments. Both keyboard and touch navigation select root, library, loan and expansion spans. Run still starts an interpreter session with the root.
- `5180ad9` and `ad2ec5d` exercised file replacement, duplicate names, CRLF and source downloads. A forced reverse delivery retained only the newest result. Edits and reset left no current artifact. Actual execution and download of compiled bytes belong to [ADV-WEB-018](ADV-WEB-018.md).
- `5ac744a` added [Lesson 84](../../../../docs/learning/phase-17.md#84--which-edit-produced-this-module), the contract and four practice prompts. The browser exercises checked correct and incorrect answers offline. See [five CFUNotes](../../../evidence/ADV-WEB-016.json). [ADV-WEB-017](ADV-WEB-017.md) will move the synchronous work into cancellable workers.

## Check for Understanding

1. With 9 in the REPL, change `4 combined` to `5 combined`. Predict both stacks after compiling and after running while Base is visible. Where does `web/app.js` obtain the root?
2. In `web/compiler.js`, why is the project revision insufficient when an older successful compile arrives after a newer failed attempt on identical text?
3. For the second `copy.kf` in `tests/compile_editor.py`, how does `web/editor.js` turn bytes 41 through 47 into a seven-character selection? How would an extra carriage return change the result?
4. In the Base exercise, why do the location and Loan buttons select different lines? Which two stack operations must precede the final drop?
5. A local open is waiting for file bytes. A learner edits the root. Which guard in `web/editor.js` stops the file read from undoing the edit, and why does guarding the compile reply alone fail?
6. Explain the two animation frames in `web/compiler.js`. Why can the browser show progress and still be unable to stop the compile?
