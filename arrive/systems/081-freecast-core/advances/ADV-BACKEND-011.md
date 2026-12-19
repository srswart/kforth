---
advance:
  id: "ADV-BACKEND-011"
  title: "Implement per-instance cells, owned buffers and rollback"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-19T16:09:09Z
  review_time_estimate_minutes: 120
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 68
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:integration, tests:e2e, docs:updated]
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/storage.md) · Follows [ADV-BACKEND-009](ADV-BACKEND-009.md)

Give direct modules typed storage with the same bounds, ownership transfers and failed-call semantics as the reference.

## Behavioral Change

Repeated calls observe successful writes. A trap restores the last committed cells and buffers in that instance.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Specify the private memory layout, reserved regions, checked offset arithmetic and allocation limits. Test aliasing locations and moving buffers in `tests/storage.rs`.
- [x] Lower declarations, reads, writes and take/replace operations. Stage updates so a Wasm trap cannot commit them. Reclaim temporary storage on re-entry.

## Bug Fixes

The earlier direct target rejected mutable declarations and buffer operations. This extends its coverage using the existing ownership checker and storage limits.

## Risk + Rollback

A trap can bypass cleanup instructions. Gate storage support on repeated failed calls and restore rejection of these declarations if state leaks.

## Evidence

- [x] Run `checksum`, `first` and `last` in `examples/storage.kf` for 10, 1 and 4. Check independent state in a second instance.
- [x] In `tests/fixtures/retained.kf` require `observe() = 300` initially, `update(0) = 404`, a trap on `update(4)` and another 404 on observation. Test allocation exhaustion.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

The [kforth workflow](../../../../.github/workflows/kforth.yml) checks the compiler and hosts. Local checks through `50b2637` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (211 tests), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (2 controls), `python3 tests/hosts.py` (204 checks) and `python3 tests/browser.py` (100 checks). Chromium 156 ran the browser cases. The full host suite passed twice, including after adding empty replacement, clone and instance checks. The earlier 26 direct programs kept identical Wasm bytes.

In Node 24 the seven new direct programs and their Rust equivalents each ran as part of a 10,253-call comparison per target. Each target had 5,112 expected traps. A deterministic sequence mixed 3,000 operations on two named slots with independent checks after every operation. After warmup, memory size stayed fixed through 128 rounds of invalid indices and 10 rounds of work, retention and division failures. In the latter test `storage-work.kf` used 129 direct pages and 103 Rust pages. The [layout](../../../../docs/tech-direction/storage.md#direct-wasm-transactions) explains the snapshot space and the cost of repacking.

## Changes Made

- Extracted shared declaration order and Wasm memory setup in `1632a8a`. All 209 prior tests passed. At `b06d718` the interpreter assertions passed and `cargo test --locked --test storage --test direct --no-fail-fast` failed on the declarations `sum`, `a` and `commits`. All twelve tests passed at `e565274`. Both routes now use the same buffer detection logic.
- The [direct wrapper](../../../../src/backend/direct.rs) starts one working table per attempt. The [storage helpers](../../../../src/backend/direct/storage.rs) detach retained bytes on first write, pack the next snapshot, then switch the active bank before publishing output. Locations survive moves across both stacks. The checker still rejects copying a buffer owner or replacing one with a live loan.
- The [host checks](../../../../tests/hosts.py) ran `checksum`, `first` and `last` for 10, 1 and 4 while a second instance kept zeroes. The [rollback example](../../../../tests/fixtures/retained.kf) produced 300, 404, a trap, 404, a retention trap and 505. The [slot fixture](../../../../tests/fixtures/direct-storage.kf) exchanges owners and checks independent copies. The [budget fixture](../../../../tests/fixtures/storage-work.kf) tests exact limits and failures one byte above them, including suppressed output.
- Four isolated changes exposed distinct failures. See the [CFUNotes](../../../evidence/ADV-BACKEND-011.json). The REPL alias trace, both Node exercises and all four practice cases with incorrect controls in [lesson 75](../../../../docs/learning/phase-16.md#75--what-survives-a-failed-write) ran against the release CLI. Both targets trapped on calls 256 and 257 of the one-byte counter.
- The combined review score is 68. Review separately in commit order. The setup and test-first changes end at `b06d718`. The transaction implementation ends at `e565274`, with a cumulative score of 50. The follow-up refactor and extra regression checks end at `50b2637`. Review the lesson and evidence separately from there. Keep staging, buffer writes and commit together because shipping any of them alone can make a failed call alter the next result.

## Check for Understanding

1. Trace `n dup >r @ 1+ r@ ! r> @` in lesson 75. Which copies are locations and why do they observe the same integer?
2. In `tests/fixtures/retained.kf`, why does `update(0)` produce 404? After `update(4)` traps, what would an observation of 405 tell you about `Storage::writer`?
3. Trace `budget(0)` and `overflow()` in `tests/fixtures/storage-work.kf`. Why does only the latter fail? Where must `committer` switch banks relative to the copies and the output publication?
4. In `tests/fixtures/direct-storage.kf`, what do `remove()` and a second `remove()` do on a fresh instance? Why must `replace(0)` still let `size()` succeed?
5. How can every `observe()` return 300 while repeated `read-large(1048576)` traps consume more memory? Which line in `Storage::start` and which check in `tests/hosts.py` cover that failure?
6. In `examples/storage.kf`, when is `data` vacant? Predict `first()` and `last()` on two instances after running `checksum()` only on the first. Which bytes must remain distinct?
