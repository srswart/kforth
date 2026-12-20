---
advance:
  id: "ADV-WEB-017"
  title: "Isolate compilation and exported calls in cancellable workers"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "backend"]
  started_at: "2026-12-19T13:08:22Z"
  implementation_completed_at: 2026-12-20T08:45:30Z
  review_time_estimate_minutes: 88
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 47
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

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/repl-contract.md#isolated-compilation-and-calls) · Follows [ADV-WEB-015](ADV-WEB-015.md)

Bound interactive work even when a valid compiled program never returns.

## Behavioral Change

The page stays responsive during a build or invocation. Stop, timeout and Reset build discard that request and preserve the console. Reset session also clears the REPL.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Design a worker protocol with request identities, byte limits, cancellation and a parent watchdog. Test a valid nonterminating loop independently of the REPL budget.
- [x] Compile and instantiate away from the UI thread. Give each run a fresh instance and copy results only after success. Terminate unresponsive workers and release stale buffers.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A stuck worker may retain memory or publish late output. Terminate on cancellation and disable compiled execution if isolation is unavailable.

## Evidence

- [x] Stop an endless loop, interact with the console during the wait and run a short successful export afterward without reloading.
- [x] Cancel during compilation, trap after a write and force a timeout. Verify no partial output or stale callback reaches a later request.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local checks through `4c5f132` passed `python3 tests/browser.py` (117 passes), including the [worker checks](../../../../tests/compiler_workers.py) and all 59 portable CLI byte comparisons through both browser APIs. `node --check` passed on each web module. `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (218 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (7 tests) passed. No remote CI run was requested.

## Changes Made

- `a483456` extracted the compiler ABI. The original 114 browser checks passed. At `13576ea`, `python3 tests/compiler_workers.py` failed with `missing isolated compiler`. `de55df8` added limit cases and corrected the blocked-worker test setup.
- `83e3cc5` added a [disposable worker per operation](../../../../web/engine.js). The parent enforces a 10-second compile deadline and a 5-second call deadline. The [contract](../../../../docs/tech-direction/repl-contract.md#isolated-compilation-and-calls) covers input and output limits, fresh instances, failure and cleanup.
- `4f3e385` wired [Stop and Reset build](../../../../web/compiler.js) into the editor and added **Examples → Worker isolation**. During `spin` the console changed 9 to 10. Stop and timeout allowed a new call without a reload. Two calls to `tick` each printed A and returned 1. `risky` published no X. A separate timeout preserved a partially defined word and its stack.
- `13035a1` and `4c5f132` checked both paths in the offline build, allowing only the local scripts of the observed workers. `c855bbe` added [Lesson 85](../../../../docs/learning/phase-17.md#85--who-can-stop-a-loop) and four verified practice cases. See [five CFUNotes](../../../evidence/ADV-WEB-017.json). [ADV-WEB-018](ADV-WEB-018.md) covers typed argument controls and module downloads.

## Check for Understanding

1. In `web/editor.js`, trace `tick` twice after stopping `spin`. Why does each call return 1 even if the console holds 10?
2. In `web/engine.js`, which thread can stop a loop that never calls JavaScript? Why check the clock again when a reply arrives?
3. What happens if the browser blocks worker construction? In `tests/compiler_workers.py`, how would you distinguish that failure from a test that never reaches Compile?
4. In `isolatedJobs.invoke`, what breaks on the second call if the original Wasm buffer is transferred? What else changes if both calls share a Wasm instance?
5. How can `tests/compiler_browser.py` observe requests while offline? What would permitting every blob URL fail to detect?
6. Which timing measurements would justify changing either timeout for a phone? Why is a five-second timeout on `spin` insufficient evidence?
