---
advance:
  id: "ADV-TOOLING-002"
  title: "Publish live compiler diagnostics over the Language Server Protocol"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "core", "checker"]
  started_at: "2026-12-19T13:11:00Z"
  implementation_completed_at: 2026-12-20T16:10:56Z
  review_time_estimate_minutes: 135
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 78
  risk_flags: [public_api, concurrency]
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/language-server.md) · Follows [ADV-TOOLING-001](ADV-TOOLING-001.md)

Make kforth checking available to editors through a local standard input and output service.

## Behavioral Change

Opening or changing a file publishes versioned diagnostics and related locations. Fixing it clears them without running the program.

Run `kforth lsp` as a local subprocess. Compare a discarded result with an accepted empty report, and compare the UTF-8 frame length with a UTF-16 edit coordinate. Replay the session against the installed command without a compiler or editor plugin.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Implement initialization, capability negotiation, open/change/close, cancellation and shutdown under `src/tooling/`. Reserve stdout for framed protocol messages.
- [x] Translate workspace results into Language Server Protocol diagnostics. Test full and supported incremental changes, dependency edits, malformed requests and shutdown.

## Bug Fixes

The original pull adapter required an unsupported client flag to include the expansion site. Pull reports now retain related locations. Closing an unsaved document without a disk copy releases the workspace entry while an older snapshot keeps its own text.

## Risk + Rollback

A cancelled or superseded report could overwrite a newer diagnostic. The [server](../../../../src/tooling/lsp/mod.rs) checks cancellation and snapshot identity before delivery. A worker can finish its current caller and stops between callers. Invalid ranges discard the entire update and require full text to resume. The only stdout writer is the protocol loop. Withdraw the native `lsp` command and adapter together to roll back. The standalone workspace API and terminal commands remain usable.

## Evidence

- [x] All 295 existing tests passed after the preparatory extraction. The first `cargo test --locked --test lsp replay_real` disconnected after usage output. The [recorded stdio session](../../../../tests/fixtures/lsp-loan.jsonl) now finds the first loan at UTF-16 `(1, 16)` and the failing drop at `(3, 4)`. The repair clears version 2. The [Python client](../../../../examples/lsp.py) also passed against an offline installation with an empty PATH.
- [x] Six [subprocess tests](../../../../tests/lsp.rs) passed 20 consecutive runs. Two callers lost access to a private word and recovered on close. Malformed JSON, oversized and truncated frames, unknown methods, full and incremental edits, related information, shutdown and early exit were exercised. A definition with `65 emit 1 0 /` produced a clean check with no output from user code. Staged division by zero reported both sites.
- [x] Seven protocol unit tests include [controlled completions](../../../../src/tooling/lsp/tests.rs) and [fragmented input](../../../../src/tooling/lsp/wire.rs). Cancelled checks and checks released after close produced no stale findings. In a separate release test all 20 diagnostic requests followed immediately by cancel and close returned `-32800` with no stray output.
- [x] The full-sync control matched the CLI on empty input. The initial pull test with standard capabilities lost the expansion site and an unsaved close retained the URI. Both passed after `d721a14`. Verified T57 through W57 and their controls in [Lesson 99](../../../../docs/learning/phase-20.md#99--what-clears-an-editor-error).

## CI Evidence Notes

Local checks through implementation `d721a14` passed. Ran `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (308), `cargo build --release --locked`, `cargo build --release --locked --example kforth_web --target wasm32-unknown-unknown`, `cargo check --locked --lib --target wasm32-wasip1`, `python3 tests/installer.py -v` (4), `node tests/perf/perf.test.mjs` (7), `python3 install.py --offline --prefix DIR` and `python3 examples/lsp.py DIR/bin/kforth`. [Hosted runs](https://github.com/srswart/freecast/actions/workflows/kforth.yml) follow a push.

## Changes Made

The review score exceeds 60. The following commit groups keep the framing, service and teaching changes separately reviewable while retaining the same recorded acceptance session.

1. `c88b14c` opens the advance. `fdc4ddd` isolates version lookup. `14badb4` and `5b8294b` specify subprocess behavior.
2. `2d69425` implements framing. `2c9fde7` connects the native command, documents and worker. `3f0f4a3` covers races. `b0a5d17` supplies an independent client.
3. `012c6ed` and `d721a14` test and fix pull and close behavior. `cb1792d` documents the server and lesson. `168f2b3` records [five CFUNotes](../../../evidence/ADV-TOOLING-002.json). Navigation follows in [ADV-TOOLING-003](ADV-TOOLING-003.md).

## Check for Understanding

1. At the last `drop` in the [recording](../../../../tests/fixtures/lsp-loan.jsonl), which owner and reference remain? Trace `swap drop drop`. Why does replacing the whole file with empty text produce a different error?
2. Two unchanged callers lose access to a word in an edited library. Which versions belong on the three [publications](../../../../tests/lsp.rs)? How would you verify all of them without depending on message order?
3. The [Python client](../../../../examples/lsp.py) encodes a message containing 🦀. Which count belongs in Content-Length? Why could ASCII escaping hide the mistake, and how could a debug print damage the next header?
4. A staged helper fails inside a library while the generated name belongs to its caller. How does [document mapping](../../../../src/tooling/lsp/documents.rs) preserve both sites for push and pull clients?
5. A request is cancelled after its check finishes but before publication. A second reader asks about the same snapshot. Why can the [workspace identity guard](../../../../src/tooling/lsp/mod.rs) alone miss this race?
6. The first change inserts an emoji and the next range splits it. What text survives? How would you extend the [atomic edit test](../../../../src/tooling/lsp/tests.rs) to show that the client can recover without closing the document?
