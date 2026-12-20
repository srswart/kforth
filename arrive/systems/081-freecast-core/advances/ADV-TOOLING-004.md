---
advance:
  id: "ADV-TOOLING-004"
  title: "Support source breakpoints through the Debug Adapter Protocol"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "runtime", "core", "checker", "repl"]
  started_at: "2026-12-19T13:11:00Z"
  implementation_completed_at: 2026-12-20T17:14:04Z
  review_time_estimate_minutes: 140
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 81
  risk_flags: [public_api, concurrency]
  evidence: ["tidy:preparatory", "tdd:red-green", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/debug-adapter.md) · Follows [ADV-RUNTIME-009](ADV-RUNTIME-009.md)

Connect a standard debugger client to an explicitly launched checked interpreter session.

## Behavioral Change

Set breakpoints, continue, step, inspect variables and stop a session. Unsupported native or compiled Wasm debugging requests receive a clear response.

Predict what a client should see on three visits to the same source line in `guard.kf`. Try reusing a reference from the first stop. Show how to preserve source identity when the file or a library changes during a stop.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Implement a local Debug Adapter Protocol transport with initialization, launch, breakpoint verification, stop events, frames, scopes and bounded variable references.
- [x] Bind breakpoints to the loaded source revision. Map stack views and errors to the interpreter. Invalidate handles on resume and terminate cleanly on disconnect.

## Bug Fixes

An early adapter rejected a request to clear a file's breakpoints when the client omitted the list. A failed request also lacked the body required by the protocol. Both cases are covered by the pipe tests.

## Risk + Rollback

A debug client selects local files and starts an interpreter. Use trusted programs and explicit launch. Only the interpreter thread owns the candidate, stop state and outgoing sequence. A reader thread can enqueue four requests while the program runs. The interpreter polls between source operations. Inspection exposes bounded descriptions and expires all frame and scope references at resume. An edited launch file, changed dependency, cancellation or trap cannot publish a successful result from the old session.

Remove the CLI entry, DAP module, example and adapter tests together to withdraw this interface. The language server can keep the shared framing and the terminal debugger still uses the existing interpreter hooks.

## Evidence

- [x] All 337 existing tests passed after extracting the shared transport. The four initial [pipe tests](../../../../tests/dap.rs) failed before the CLI knew `dap` and passed after wiring the checked session. The second test pass began with six failures, including clearing breakpoints and validating error replies. All eight passed after the fixes.
- [x] The [Python replay](../../../../examples/dap.py) rejected the comment on line 1 of [guard.kf](../../../../examples/guard.kf). It stopped on line 3 with 0, 4 and −5, stepped out to main after the zero branch, rejected an expired reference and finished at 5. The step-over test crossed the first call on line 10 from column 7 to column 13. Checked all 56 replay messages against the concrete definitions in the [Microsoft schema](https://github.com/microsoft/debug-adapter-protocol/blob/main/debugAdapterProtocol.json).
- [x] Tests reached Triple and Base through out-of-order attachments, stepped into embedded source, cancelled a pending cell write and letter, paused a loop, rejected an edited caller and library, and located division by zero without leaking stdout. Native and compiled Wasm requests failed explicitly.
- [x] Checked T60, D60, R60 and W60 against correct and incorrect outcomes. Imported and checked the anchors of all five [CFUNotes](../../../evidence/ADV-TOOLING-004.json). Ran all four [Zed task commands](../../../../examples/zed/tasks.json) with substituted variables including a filename with spaces. Zed was unavailable for a live walkthrough. The extension belongs to [ADV-TOOLING-005](ADV-TOOLING-005.md).

## CI Evidence Notes

Local checks through `2695a0e` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (345 passed), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7 passed) and `python3 tests/installer.py -v` (4 passed). Built release examples `inspect_package` and `kforth_web`, the latter for `wasm32-unknown-unknown`. Checked the library for `wasm32-wasip1`. Ran the workspace and terminal debugger examples, installed offline and ran the three stdio clients with an empty PATH. Repeated `cargo test --locked --test dap` 20 times. No hosted CI run is claimed.

## Changes Made

The combined review score exceeds 60. Review the changes in these groups. A single launch and its tests exercise transport, source identity and inspection together.

1. `a889ab4` starts the advance. `2da157a` moves the [wire format](../../../../src/tooling/wire.rs) without changing LSP behavior.
2. `d821532` specifies the client contract. `17eb14a` connects [dispatch](../../../../src/tooling/dap/mod.rs) to the existing debugger.
3. `e1aec6b` adds a second client and negative cases. `2695a0e` corrects protocol handling.
4. `69ef9f2` covers the [protocol](../../../../docs/tech-direction/debug-adapter.md) and [Zed](../../../../docs/tech-direction/zed.md). `d90f4b8` adds [Lesson 102](../../../../docs/learning/phase-20.md#102--why-did-this-reference-expire). `b073ad9` records the experiments.

## Check for Understanding

1. Predict the three arguments and caller prefixes at `dup` in [guard.kf](../../../../examples/guard.kf). If the whole file is just `42`, how can [dispatch](../../../../src/tooling/dap/mod.rs) miss a verified breakpoint by skipping the entry callback?
2. Walk from `stackTrace` to `variables` in the [stop view](../../../../src/tooling/dap/inspect.rs). How could a reference saved at the first `dup` return 4 even though the final answer is correct?
3. In [combined.kf](../../../../examples/library/combined.kf), attach Triple before Base. How does the [source map](../../../../src/tooling/dap/source.rs) find the right file for a stop in Triple? Why is a verified breakpoint insufficient evidence?
4. While paused, a library's divisor changes from 0 to 1 without changing file length or modification time. What should [source](../../../../src/tooling/dap/source.rs) return and what should continuing do?
5. At the stop after `9 score ! 65 emit`, where can the [client](../../../../tests/dap.rs) see the new value and letter? Compare the events for disconnect, a division trap and successful completion.
6. The [Python replay](../../../../examples/dap.py) prints 5. How could a stricter client still reject its exchange? Which response schema should validate the deliberately expired handle, and which sequence field ties it to the request?
