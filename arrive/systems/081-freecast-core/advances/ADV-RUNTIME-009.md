---
advance:
  id: "ADV-RUNTIME-009"
  title: "Step through checked words and inspect both stacks"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "tooling", "checker", "repl", "core"]
  started_at: "2026-12-19T13:11:00Z"
  implementation_completed_at: 2026-12-20T16:51:29Z
  review_time_estimate_minutes: 137
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 79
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/repl-contract.md#interpreter-debugging) · Follows [ADV-TOOLING-001](ADV-TOOLING-001.md)

Expose a bounded, read-only view of interpreter execution at source-level stops.

## Behavioral Change

Pause before a word, step into or over a call and inspect frames, data, return values, owners, loans and tentative storage without moving a value.

Trace `9 4 >r 2 + r> *`. Predict whether scanning all occupied slots can reconstruct the stack after `>r` and `+`. Compare stopping on a call, entering its body and aborting a write inside it.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Trace `src/runtime/mod.rs` and the checker's slot assignments. Preserve source stops for shuffles that emit no runtime operation, and map generated code to its origin.
- [x] Implement pause, resume, step out and abort with bounded snapshots. Keep the same instruction budgets, rollback and final results as ordinary interpretation.

## Bug Fixes

The first stepping implementation consulted the parent frame’s remaining work. A worker can exhaust the shared allowance earlier. Stops now respect the same shared budget used by the interpreter.

## Risk + Rollback

Copying a runtime value can change the cost of a subsequent mutation or consume a task. [Snapshots](../../../../src/runtime/debug/view.rs) own bounded descriptions. They contain no handles into the machine. Hosts decide whether to keep those copies. The debugger pauses the parent thread synchronously and workers can continue. Abort discards the same candidate as an ordinary failing submission. Interpreter clients should explicitly abort on loss of input.

Withdraw the two Session entry points, trace hooks, helper methods and example together. The ordinary interpreter remains the execution path. There is no second evaluator, source grammar change, new package or protocol transport.

## Evidence

- [x] The preparatory extraction passed all 322 existing tests. `cargo test --locked --test debug` first failed to import `kforth::debug`. Seven initial cases passed after wiring the interpreter. The worker-budget regression then saw `Some(0)` at the last stop instead of `Some(1)`. The final [15 debugger tests](../../../../tests/debug.rs) passed with both zero and two configured workers.
- [x] The [terminal trace](../../../../examples/debug.rs) shows data `[11]` and return `[4]` before `r>` and finishes at 44. Entering `share` in [guard.kf](../../../../examples/guard.kf), stepping out and continuing gives 5. Traced runs agree with ordinary runs for loops, generated words, quotations, buffers, generics and tasks.
- [x] Stops expose the owner of a shared or exclusive loan. A callback can retain its display after the loan ends. Aborting after `!` and `emit` preserved the existing stack and cell, hid the new definition and published no output. A division trap after a tentative buffer write preserved the original bytes. A failing check produced no stops.
- [x] All four [Lesson 101](../../../../docs/learning/phase-20.md#101--where-did-the-4-go) exercises were checked against correct and incorrect solutions. The five [CFUNotes](../../../evidence/ADV-RUNTIME-009.json) were imported and verified. The earlier output-publication note was reattached after repeating its 31- and 32-copy image checks.

## CI Evidence Notes

Local verification through `be7c4e4` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (337 passed), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7 passed) and `python3 tests/installer.py -v` (4 passed). Built release examples `inspect_package` and `kforth_web`, the latter for `wasm32-unknown-unknown`. Checked the library for `wasm32-wasip1`. Ran the workspace example, the offline installation and both stdio language server clients. Replayed the debugger in debug and release builds and compared the output. Repeated `cargo test --locked --test debug` ten times alternating `KFORTH_WORKERS=2` and `0`. No hosted CI run is claimed.

## Changes Made

The combined review score exceeds 60. Review these commit groups separately.

1. `a5f13f1` records the objective and `84dd270` isolates storage descriptions and prompt visibility.
2. `45623ce` specifies the observer API. `1a086c7` connects [session transactions](../../../../src/repl/mod.rs), the [interpreter](../../../../src/runtime/mod.rs) and [source stepping](../../../../src/runtime/debug.rs).
3. `9930a35` and `0397406` exercise failure and control paths. `c7edf61` corrects the shared allowance. `02e8a3f` prepares the bounded declaration window once.
4. `be7c4e4` adds the terminal example, `40baf8b` the teaching material and `677eca9` the experiment records.

## Check for Understanding

1. In `9 4 >r 2 + r> *`, what do both stacks contain immediately before `r>`? Why can the [interpreter](../../../../src/runtime/mod.rs) leave the 4 in its original slot?
2. Walk through the [loop transfer](../../../../src/runtime/debug.rs) when two values exchange slots. How could the result still be correct while the second stop shows a duplicate value?
3. At `len` in `"café" string & len nip`, how does the [display](../../../../src/runtime/debug/view.rs) connect the loan to its owner? How could holding a copy of the runtime string change a later write?
4. Suppose a program has 3000 declarations and pauses after changing its first cell. Which storage information can the [debugger](../../../../src/runtime/debug.rs) prepare once, what must it read again and what survives abort?
5. A stop callback runs an unrelated REPL submission on the same thread. How can that affect the [instruction allowance](../../../../src/runtime/tasks.rs) even if both programs return the correct results?
6. A worker executes two instructions before the parent reaches `join`. What can the [client](../../../../tests/debug.rs) inspect without collecting the result? Why can the final allowed stop differ from that of a parent running alone?
