---
advance:
  id: "ADV-BACKEND-012"
  title: "Lower owned strings and temporary loans"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "runtime", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-19T16:32:26Z
  review_time_estimate_minutes: 95
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 54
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Follows [ADV-BACKEND-011](ADV-BACKEND-011.md)

Preserve UTF-8 bytes, moves, borrowing and resource limits in the direct compiler.

## Behavioral Change

Programs can move a string through a helper, append text, mutate under an exclusive loan and inspect the result.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Trace `examples/text.kf` from literal data through `greet` to the final release. Compare the checked owner and loan IDs with the integer local mapping.
- [x] Emit bounded allocation, transfer, length, mutation and release operations. Reuse the checker's loan decisions and test repeated calls near capacity.

## Bug Fixes

The direct compiler previously rejected owned strings. The source checker and the default Rust target retain their existing behavior.

## Risk + Rollback

An obsolete handle might survive relocation. Keep managed string operations disabled if mutation or recovery corrupts another live value.

## Evidence

- [x] Check `message_size() = 4` and a separate `"é" string & len nip` result of 2. Repeat across fresh instances and calls.
- [x] Reject `tests/fixtures/loan-error.kf` before emission. Force capacity failure and verify the next small call succeeds.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local checks through `bf34419` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (211 tests), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (2 controls), `python3 tests/hosts.py` (215 checks) and `python3 tests/browser.py` (101 checks). Chromium 156 ran the browser cases. The [workflow](../../../../.github/workflows/kforth.yml) runs on GitHub. No remote run is claimed here.

Node 24 ran five [string programs](../../../../tests/hosts.py) on both Wasm targets. Over 32 calls on each of two fresh instances per program, `message_size()` returned 4, `utf8-nip()` returned 2 and `independent()` returned 26. Sixteen cycles of exact and excess text work, clone limits and small retries held direct memory at 86 pages after warmup. A second instance always reported 0 in its saved cell.

## Changes Made

- `355f252` shared the interpreter and task text limit and extracted Wasm page growth. The 211 tests passed. All 33 previously covered direct programs kept identical binaries through the implementation.
- `8071c90` reproduced `unsupported type String` in `greet` with `cargo test --locked --test direct`. All three tests passed at `120cc0c` with Cargo absent from the direct CLI test path. The checker still rejects the live loan in [loan-error.kf](../../../../tests/fixtures/loan-error.kf), owner duplication and noninteger exports.
- The [emitter](../../../../src/backend/direct.rs) maps `message_size` owner 2 and loans 3 and 5 to separate locals holding the same handle. The [string helpers](../../../../src/backend/direct/strings.rs) intern literals, grow payloads and recycle descriptors on owner release. The wrapper resets the free list with the arena. The [storage contract](../../../../docs/tech-direction/storage.md#direct-wasm-strings) explains allocation and text work.
- The [boundary fixture](../../../../tests/fixtures/text-work.kf) charges 64 bytes per iteration. Direct `grow(65537)` traps, publishes zero bytes and keeps the previous 65536. The next `grow(1)` returns 32. Ordinary Rust-backed Wasm has no equivalent text meter and returns 2097184 on the larger call. Keep this difference visible in later parity work.
- The first shared REPL stress case exceeded the interpreter step budget. The compiled browser probe still runs 100,000 empty clone pairs. The shared case runs 100. The first host run also selected the buffer fixture by its identically named `independent` export. `bf34419` scopes the probe by path and adds a three-call stale handle test.
- [Lesson 76](../../../../docs/learning/phase-16.md#76--what-moves-when-a-string-grows) and T34 through W34 ran with correct and incorrect controls. Removing either text charge in separate disposable builds moved the first failure to 131,073 iterations. Only the missing literal charge let the literal-only loop run that far. Five other experiments are in [CFUNotes](../../../evidence/ADV-BACKEND-012.json).

## Check for Understanding

1. Trace `"Hi" string greet &mut "?" push & len` in `examples/text.kf`. Which checked IDs in `message_size` hold the same handle? Which value survives `swap drop`?
2. In `tests/fixtures/direct-strings.kf`, why does `independent` produce 26? Predict what happens if `clone` copies only the handle and `nip` releases it before the second `len`.
3. In `loans`, why can `& drop` precede `&mut`? What goes wrong if the dropped shared loan puts its owner's descriptor on the free list?
4. Which copy preserves the first two bytes when `é` grows to `é🙂`? How could `len` still return 6 with those bytes missing?
5. Why must `recycle(100000)` reuse descriptors even when the work meter never decreases? Why clear that free list before `repeat-text(20)` on the same instance?
6. Derive the largest successful direct `copy-size` argument from the 32-byte literal, append and clone charges. How would a four-byte emoji chunk change that boundary? Which earlier writes survive a trap?
