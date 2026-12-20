---
advance:
  id: "ADV-BACKEND-015"
  title: "Transfer owned messages across bounded Wasm channels"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-20T03:00:05Z
  review_time_estimate_minutes: 116
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 60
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-12a-tasks-and-channels) · Follows [ADV-BACKEND-014](ADV-BACKEND-014.md)

Implement one-slot queues, pending sends, endpoint closure and deterministic deadlock errors.

## Behavioral Change

A caller can start a second send while the queue is full. Receiving the first value lets that send complete. The caller can then join the send and drain the queue in order.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Translate the endpoint transitions in `tests/channels.rs` into direct target cases including task-backed messages and nested text owners.
- [x] Track the queued and pending payloads separately. Resolve close, receive and join consistently and reclaim all outstanding work after a trap.

## Bug Fixes

The direct compiler previously rejected all channel endpoints. The source checker and the default Rust target retain their existing behavior.

## Risk + Rollback

Deadlock must trap immediately. Run the host probes with a timeout. If order, deadlock or rollback diverges from the reference, disable direct channel emission and use the Rust target while investigating.

## Evidence

- [x] Run the complete `examples/tasks.kf` on both Wasm targets. Require `ordered() = -300` and `sizes() = 34` with the other two exports unchanged.
- [x] Join a blocked send before receiving, close a receiver with pending work and attempt an empty receive. Check the next call starts cleanly.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local checks through `0cc5993` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (215 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (2 checks). The ten tests from `cargo test --locked --test tasks --test channels` passed at `KFORTH_WORKERS` values 0, 1 and 2. The 54 previous direct programs retained identical binaries. See the [CI workflow](../../../../.github/workflows/kforth.yml). No remote run was requested.

Both runs of `timeout 650 python3 -u tests/hosts.py` passed 259 checks across native, WASI, Rust-backed Wasm and direct Wasm. The second run included 35 result and output checks per Wasm target for [channel work](../../../../tests/fixtures/channel-work.kf). `timeout 400 python3 -u tests/browser.py` passed 106 checks, including comparisons of the original task example and [channel transitions](../../../../tests/fixtures/direct-channels.kf) with the two REPLs.

The release compiler built four direct modules with an empty `PATH` and offline Cargo home. Node 24 ran 904 calls per target with 116 expected traps per target under a 20-second watchdog. All eight modules had zero imports. The direct modules stayed at one page each across four cycles. The cell set by `good(7)` survived all six failing operations. Each failure published zero bytes. The next successful call published A and a second instance kept its own initial cell.

## Changes Made

- `972ca73` made flattened record fields available before reserving storage globals. All 214 previous tests passed. `17b4445` added [failing tests](../../../../tests/direct.rs) for channel operations in the task example and generated definitions. Both failed on `Receiver<i32>`.
- The original advance and plan expected 41 for `sizes`. The [unmodified example](../../../../examples/tasks.kf), existing host tests, Rust build and both REPLs establish 34. The first message contains three bytes and the second four. `17b4445` corrected the expectation. The four exports give 500, −300, −300 and 34 on both Wasm targets.
- `240cbfe` added the [direct channel emitter](../../../../src/backend/direct/channels.rs) with separate queued and pending owners, shared work limits and per-call reuse. All seven direct tests passed. In a separate build using only the closed flag at join, the blocked send succeeded and saved 10, while a completed send after receiver closure trapped. Both transitions are covered.
- `bdfa765` added repeated worker results behind a full queue. See the [five CFUNote experiments](../../../evidence/ADV-BACKEND-015.json). `0cc5993` added [Lesson 80](../../../../docs/learning/phase-16.md#80--when-can-a-send-finish). Exercises T38 through W38 include successful, reversed and failing paths on both Wasm targets.

## Check for Understanding

1. Trace `sizes` through both receives. Where does the pending handle wait, which message owns the worker ticket, and why is the final result 34?
2. In `both`, why can the second receive precede the join? If the pending worker's value moved but its job tag disappeared, why could `ordered` pass and `queued(8)` trap?
3. Compare `cancelled` and `delivered`. Both close the receiver before joining. Which transition decides whether the send succeeds? What would the parent commit if cancellation were mistaken for completion?
4. Trace the two strings in a `Mail` through `queued`. Which actions spend transfer bytes? How could adding a charge at `send` make eleven trips exceed 1 MiB?
5. In `recycle(4000)`, why can every returned number stay correct while the Wasm memory grows? Which allocations cost no text bytes, and when can their descriptors be recycled?
6. What could happen if a fresh export reset the arena cursor but retained the old list of closed channels? How would calling `ordered` just before `sizes` expose this?
