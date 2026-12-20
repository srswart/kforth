---
advance:
  id: "ADV-BACKEND-014"
  title: "Execute scoped tasks with a bounded Wasm scheduler"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-20T02:30:16Z
  review_time_estimate_minutes: 100
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 54
  risk_flags: [concurrency]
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-BACKEND-013](ADV-BACKEND-013.md)

Preserve task ownership, worker isolation, shared budgets and failure propagation on a single browser thread.

## Behavioral Change

The direct browser module runs each worker inline at spawn. A caller can join independent jobs in either order. Each handle yields its own result exactly once. A worker trap aborts the entire public call.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Compare `src/runtime/tasks.rs` and `tests/tasks.rs` with generated Rust. Model private stacks, transfer accounting and per-entry limits.
- [x] Emit cooperative work and joins with cancellation and cleanup on failure. Keep the checker's transitive worker restrictions.

## Bug Fixes

The direct compiler previously rejected all task handles. The source checker and the default Rust target retain their existing behavior.

## Risk + Rollback

A leaked job could consume the next call's budget. Disable task emission if a fresh entry can observe an abandoned handle.

## Evidence

- [x] Match `total() = 500` and `difference() = -300` from the task definitions in `examples/tasks.kf` using a focused fixture until channels land.
- [x] Test the ninth live job, a trapping worker and a successful retry. Reject a copied handle and a hidden mutable-state read.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local checks through `a3afcb5` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (214 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (2 checks). The ten tests from `cargo test --locked --test tasks --test channels` also passed with `KFORTH_WORKERS` set to 0, 1 and 2. The 52 previous direct programs retained identical binaries. See the [CI workflow](../../../../.github/workflows/kforth.yml). No remote run was requested.

`python3 tests/hosts.py` passed 249 checks across native, WASI, Rust-backed Wasm and direct Wasm. `python3 tests/browser.py` passed 105 checks, including agreement between the two REPLs and the [task fixture](../../../../tests/fixtures/direct-tasks.kf). The direct release compiler built both new fixtures with an empty `PATH` and empty offline Cargo home. In Node 24 each Wasm route passed 588 calls, with 40 expected traps, across four cycles. Neither module had imports. The direct [budget fixture](../../../../tests/fixtures/task-work.kf) stayed at one page. A separate instance kept its original saved cell throughout.

## Changes Made

- `1d028a8` shared the limits from [runtime tasks](../../../../src/runtime/tasks.rs), module detection, string field traversal and byte charging. All 213 existing tests passed. `7435e8b` added [two failing compiler checks](../../../../tests/direct.rs) that reported `unsupported type Task<i32>` in `total`. The separate work fixture failed on the same type in `risky`.
- `c406da0` added the [direct scheduler](../../../../src/backend/direct/tasks.rs), zero-depth dispatch and flattened task results. All six direct compiler tests passed. Both join orders gave −300, and total gave 500. No worker remains to cancel after a trap because the call stack unwinds synchronously. The checker rejects a copied handle, a borrowed owner and a read of mutable state hidden behind a helper. Channels still fail explicitly.
- `6b0b354` added independent tests of the two transfer directions after an echo test missed double charging the input. The first host run passed both Wasm paths but expected the wrong stream for a silent command. `780ca35` corrected the native and WASI expectation to a plain 0 on stdout. The full rerun passed, including 24 result and output checks per Wasm route on the work fixture.
- `a3afcb5` adds [Lesson 79](../../../../docs/learning/phase-16.md#79--when-is-a-task-finished) and exercises T37 through W37. The REPL trace and both Wasm builds passed their positive and negative controls. See [five controlled experiments](../../../evidence/ADV-BACKEND-014.json).

## Check for Understanding

1. In `difference`, which result and which handle remain just after the first `join`? Why do both `first` and `difference` give −300, and which error would `total` miss?
2. In `private-depth(8)` what do the parent’s 77 and saved 9 contribute to the worker? Follow the call through `nested` and `execute`. Why could `selected(0)` pass with an incorrect worker depth?
3. In `replies(1)` which fields must cross the loop back edge together? Why can the second call to `flip` reuse the same globals while the first result is still live?
4. Why do eight completed but unjoined tasks exhaust the live limit while `starts(64)` succeeds? Trace the saved cell and published byte count across `risky(4)`, `risky(0)` and `risky(3)`. What cleans up an unjoined sibling?
5. Account for all 100,000 steps in `steps(9999)`. How could an emitter that skips one kind of stack operation get both `steps(9999)` and `steps(10000)` right and still fail `one-more(9999)`?
6. Count the nested string bytes in one round trip of `Mail`. Why does the seventeenth trip fail? Which two extra calls distinguish an uncharged task result from an uncharged input?
