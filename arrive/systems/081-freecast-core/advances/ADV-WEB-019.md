---
advance:
  id: "ADV-WEB-019"
  title: "Reopen locked libraries in the offline playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "packages", "hosts", "repl"]
  started_at: "2026-12-19T13:10:00Z"
  implementation_completed_at: 2026-12-20T15:19:13Z
  review_time_estimate_minutes: 116
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 64
  risk_flags: [public_api]
  evidence: ["tidy:preparatory", "tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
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

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/repl-contract.md#locked-browser-projects) · Follows [ADV-CORE-012](ADV-CORE-012.md)

Prove that the same source package can be shared by two projects across the CLI and the browser.

## Behavioral Change

Open a verified bundle locally, inspect the selected modules, run or compile either example and export a project that the CLI can reopen.

Make the locked selection explicit in Libraries. Verify the supplied lock and bundle together before swapping the editor contents. Keep the live console independent until Run succeeds. Show why restoring an edited dependency requires the original bytes while a caller can change without repinning.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Surface package identities and errors in the editor. Reuse the bounded reader and preserve the previous working project until the new one validates.
- [x] Round-trip the two `examples/library` consumers between terminal and standalone playground in `tests/browser.py`. Compare locks and exports on a clean offline host.

## Bug Fixes

The first implementation cancelled a newly selected root when a delayed dialog close arrived. The editor now retires old reads on opening the picker and checks that the dialog is still open before installing a bundle. The single-file download now preserves original CRLF bytes even after the browser displays LF in a textarea.

## Risk + Rollback

The external lock protects the dependencies. Review the caller separately. The reader stages a bounded, complete project before activation. A failed import leaves the editor, build and console in place. On success the build expires and only a successful Run replaces the console. Edited libraries block Run, Compile and export until restored or replaced by a verified bundle.

To withdraw the feature, remove the locked controls and bridge together. The ordinary attachments and the existing terminal bundle commands still use their original formats.

## Evidence

- [x] All 283 prior Rust tests passed after the preparatory refactor. The first new [locked execution test](../../../../tests/bundles.rs) failed because the session lacked `run_locked`. The initial browser check could not locate the bundle picker. Both passed after implementation.
- [x] The [browser suite](../../../../tests/browser.py) runs [two round trips](../../../../tests/browser_bundles.py) from CLI-created inputs after removing the checkout. Standalone Chromium with network disabled produced 20 for Combined and 4 for Difference on desktop and touch respectively. The downloaded Wasm matched direct CLI output byte for byte and ran in a separate context. The returned bundles reproduced the input bytes and the CLI verified the same lock with an empty cache and PATH.
- [x] A changed byte, missing Base, wrong lock and a valid project larger than the combined editor limit all failed without replacing files. A saved Double token still yielded 8 and the previous Wasm download survived. Later editing a dependency removed the download and blocked use. Restoring the dependency retained caller edits.
- [x] Delayed reads lost to a newer selection. After fixing the dialog timing regression, the old library workflow passed three consecutive times on each screen size. A 112-byte CRLF dependency round-tripped exactly. Checked [T55 through W55](../../../../docs/learning/checks.md#offline-playground-projects), including a caller edit to 7 that produced 35 after restoring the libraries.

## CI Evidence Notes

Verified locally through `8b95ef5`. Passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (284), release builds, the browser Wasm build, `cargo check --locked --lib --target wasm32-wasip1`, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4) and an offline `dist/package.py` build. `python3 tests/browser.py` passed 146 checks including both locked round trips and 69 compiler comparisons. Touch was emulated. See [GitHub Actions](https://github.com/srswart/freecast/actions/workflows/kforth.yml) for hosted runs.

## Changes Made

The review score exceeds 60 across the adapter, UI, failure controls and course material. Review the changes in these groups.

1. `57568f9` opened the advance. `68f49d1` isolated linked session replacement. `49bd448` added failing Rust and browser controls.
2. `909b27f` added the [Wasm adapter](../../../../src/web/bundle.rs) and [locked execution](../../../../src/repl/mod.rs). `9907bf8` connected the [engine](../../../../web/engine.js), [editor](../../../../web/editor.js), compiler and sample bundles.
3. `1d6f8d2`, `dac184e` and `b82c7f7` cover late reads, size limits, line endings and the original file picker. `3a8767c` and `8b95ef5` add [Lesson 97](../../../../docs/learning/phase-19.md#97--what-survives-a-failed-open) and [five CFUNotes](../../../evidence/ADV-WEB-019.json). This completes Phase 19.

## Check for Understanding

1. After running Combined, enter `4 ' Double::scale`. Why does a later [compiled call](../../../../web/compiler.js) to `combined(4)` leave the token alone? Trace `execute` after a failed import.
2. How can a [browser assertion](../../../../tests/browser_bundles.py) that finds `base.kf` anywhere on screen report success too soon? Which state should remain visible when Base is missing from the candidate?
3. A Windows file shows LF in the [editor](../../../../web/editor.js). Where should its unedited download obtain the bytes? How would you detect silent changes if both programs still return 20?
4. If an old read finishes after you select Difference, which [selection checks](../../../../web/editor.js) keep it from changing the project? How could the close event itself cancel a subsequent file choice?
5. Why does the [engine](../../../../web/engine.js) copy the returned bundle before another console submission? Design a test that distinguishes a copied result from a view into Wasm memory.
6. How would you [delay exactly one upload](../../../../tests/browser_bundles.py), open another sample, then prove both that the newer choice won and that later file imports still work?
