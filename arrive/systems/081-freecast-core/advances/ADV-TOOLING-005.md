---
advance:
  id: "ADV-TOOLING-005"
  title: "Ship and verify a first editor integration"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "core", "hosts"]
  started_at: "2026-12-19T13:11:00Z"
  implementation_completed_at: 2026-12-20T17:51:21Z
  review_time_estimate_minutes: 211
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 114
  risk_flags: [public_api, concurrency]
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "New editor code has a separate SDK and workspace. The installer already checks a staged executable."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/zed.md) · Follows [ADV-TOOLING-003](ADV-TOOLING-003.md), [ADV-TOOLING-004](ADV-TOOLING-004.md)

Complete the edit, diagnose, navigate, debug and repair workflow in one documented editor using the public protocols.

## Behavioral Change

A learner can install the tools, open an example project, find a loan error, repair it and step through the corrected word.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Provide a thin reference client under `editors/` with Zed as the first host. Document executable discovery, version checks, workspace trust and manual configuration for other clients.
- [x] Package a reproducible local install and smoke test with `install.py` and `tests/installer.py`. Record protocol transcripts, one real editor walkthrough and an uninstall check.

## Bug Fixes

Tree-sitter initially split `0=` into two tokens. Equal lexical priority lets the longer word win. With the first adapter, Continue could show a running thread even after the breakpoint event. A client-requested resume now gets one acknowledgement. For Zed the adapter also spaces an immediate repeat stop at least 25 ms from the reply. An optional thread refresh after termination returns an empty list. The grammar checkout uses the authenticated Git URL with its `.git` suffix.

## Risk + Rollback

The [extension](../../../../editors/zed/src/lib.rs) relies on Zed's worktree trust. Treat executable overrides, library paths and saved launch files as trusted inputs. Checking an open file never launches a debug session. The adapter accepts interpreter launches and read-only inspection. The Zed timing workaround is empirical and may need revisiting on another release or a busy host.

Uninstall the development extension in Zed. Remove optional settings and task entries you copied. The CLI and public stdio protocols remain available. The compiler does not depend on Zed's SDK. The [installer](../../../../install.py) removes the separately managed command only on explicit uninstall.

## Evidence

- [x] No preparatory refactor was needed. Both new installer tests failed with unknown `--zed`. The first grammar run found no language and the first Rust client tests failed to compile without the extension. The two grammar cases, four extension tests and six installer tests now pass. An older binary with the same version and missing `dap` failed before replacement.
- [x] Ran Zed 1.33.0 on Linux using an isolated X display and software Vulkan. Restricted Mode highlighted the file with neither service started. Trust enabled LSP. Edited [loan.kf](../../../../examples/zed/loan.kf), inspected the loan diagnostic and undid the change. Jumped from `Triple::scale` to `triple.kf` line 4. [Protocol excerpts](../../../../docs/tech-direction/zed.md#recorded-session) record the exchange.
- [x] Stopped before `len` and saw the owner, shared reference and saved 4. Step Over showed 5 and the same 4. Continue produced `[ 9 ]` as did the terminal file debugger. Terminating a separate run at the breakpoint published no result. Removing the redundant event alone left Zed showing a running thread. With the interval the editor requested the new scopes. The [regression test](../../../../tests/dap.rs) covers the observed requests including the late thread refresh.
- [x] Tested removal in Zed and checked the CLI still worked. Reinstalled from a fresh GitHub clone with the corrected grammar URL. Zed fetched `b000636` and built the development extension. Repeated the loan walkthrough directly against the installed command and ran Combined libraries to `[ 20 ]`. The [installer tests](../../../../tests/installer.py) cover CLI removal and run three independent Python clients.
- [x] Verified T61, D61, R61 and W61 with controls in [Lesson 103](../../../../docs/learning/phase-20.md#103--why-did-the-debugger-stay-on-line-5). Imported five [observations](../../../evidence/ADV-TOOLING-005.json) and checked every anchor.

## CI Evidence Notes

Local checks through `c1799cf` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (346 passed), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7 passed) and `python3 tests/installer.py -v` (6 passed). Built release `inspect_package` and `kforth_web` examples, the latter for `wasm32-unknown-unknown`. Checked `wasm32-wasip1`. Installed offline, ran the workspace and terminal debugger examples and exercised the LSP and DAP clients with an empty PATH. The 52-message Python DAP replay passed schema validation.

From `editors/zed` ran `cargo test --locked` (4 passed), `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo build --release --locked --target wasm32-wasip2`. From the grammar directory ran Tree-sitter 0.25.10 tests (2 passed) and parsed 37 sample and standard library files. The final GitHub grammar URL from `7fffaa6` was tested with a direct shallow fetch and in the editor. [GitHub Actions run 10](https://github.com/srswart/freecast/actions/runs/50658774549) passed all three platform installers but rejected the missing loan example in the fixture inventory. Registered the sample in [the host matrix](../../../../tests/hosts.py) and added a browser export that calls its private main. The corrected inventory has 182 expected browser runs. The new case returned 9 on native, Wasmtime, browser Wasm and direct Wasm, with an unchanged interpreter trace.

## Changes Made

The combined review score exceeds 60. Review these groups separately. Most added lines belong to the generated parser and SDK lockfile.

1. `050fa40` chooses Zed. `096fd09` adds the first controls. `b000636` pins the grammar source and parser together.
2. `1a1daa7` checks the staged CLI. `515b5d3` and `a78dd16` provide the separate editor project, example worktree and Rust client.
3. `1cac239` and `14a1cca` close the resume protocol gap. `98cd8ee` and `c1799cf` handle the rapid stop and post-termination refresh.
4. `84db3c3` and `7fffaa6` cover setup and grammar access. `7b7bfd9` and `3246803` record the lesson and CFUNotes.

## Check for Understanding

1. How can the [grammar](../../../../editors/tree-sitter-kforth/grammar.js) recognize both `0=` and `-1`? Why can it highlight a program the checker rejects?
2. A fresh install passes `kforth --version` but the editor cannot build or launch. How do you distinguish a grammar checkout failure from missing `dap` support or a login PATH problem?
3. The folder name contains a space. Walk through [file_uri](../../../../editors/zed/src/lib.rs) and the library map. Why could a jump to Triple fail with a missing Double diagnostic?
4. In [loan.kf](../../../../examples/zed/loan.kf), what is on each stack before `len` and after stepping once? Why does the browser call `loan` while the debugger starts at `main`? What changes if you replace `len nip` with `swap drop len` in an unsaved buffer?
5. A [breakpoint](../../../../src/tooling/dap/mod.rs) is verified and the next stop is on the wire. How can the UI still show a running thread? Which subsequent request proves Zed inspected that stop?
6. Why might there be a `threads` request after `terminated`? Compare the expected output and thread list for completion and cancellation. How could a second client test the same behavior?
