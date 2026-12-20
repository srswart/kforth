---
advance:
  id: "ADV-HOSTS-013"
  title: "Exercise the browser compiler offline and on narrow screens"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "web"]
  started_at: "2026-12-19T13:08:22Z"
  implementation_completed_at: 2026-12-20T09:26:51Z
  review_time_estimate_minutes: 76
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 41
  risk_flags: []
  evidence: ["tests:unit", "tests:integration", "tests:e2e", "automation:controls", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [quality]
  work_products: [test_automation]
  practices:
    automation_control_validation:
      status: applied
  status: complete
---

## Objective

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/repl-contract.md#arguments-and-downloads) · Follows [ADV-WEB-018](ADV-WEB-018.md)

Prove the complete edit, diagnose, compile, run and download cycle on both supported playground distributions.

## Behavioral Change

A laptop or phone-sized viewport can finish the workflow with network access disabled after loading.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Extend `tests/browser.py` for static hosting and the single-file build from `web/build.py`. Include touch-sized controls, keyboard navigation and long diagnostics.
- [x] Record requests and artifacts. Exercise stale builds, worker interruption, independent download execution and recovery of a prior console definition.

## Bug Fixes

No product changes were needed. The advance adds browser regression coverage.

## Automation Design and Oracle

[Workflow](../../../../tests/compiler_offline.py) drives the built playground. An incorrect library header forces a scrolling diagnostic. Follow its location, repair the header and change the helper from addition to subtraction. Compare the signed result and exact report output to fixed expectations. Compare saved bytes to a separate CLI build of the intended root and library. Invoke the saved exports again in a [fresh offline host](../../../../tests/compiler_exports.py) without playground code.

## Test Data and Environment

Synthetic kforth input extends [format.kf](../../../../examples/format.kf). Each case creates a fresh Chromium context. The local static site loads from loopback, then goes offline at readiness. The standalone case starts offline with the contents of `target/kforth.html` in a blank page. See the [results and limitations](../../../../docs/evaluations/phase-17.md).

## Control Validation

Five independent cases must trigger specific failures. Each distribution attempts a denied request. Other cases hide Compile, remove it from the tab order or substitute an earlier real worker result under the current ID. The stale file must run and yield the old answer before the byte check rejects it. A timeout or unrelated exception fails the test.

## Stability and Operations

`python3 tests/browser.py --compiler-offline` runs the workflow alone. [The full browser suite](../../../../tests/browser.py) includes it by default. Bounded waits check panel states, stack results and worker closure. Each run prints its evidence directory under `target/compiler-offline/`. The first failure stops the suite with the step, viewport, browser version, request log and a screenshot when available. The runner deletes downloads after reading and closes contexts between cases.

## Risk + Rollback

A warm cache can conceal dependencies. Routing disables the HTTP cache and service workers are blocked. If either distribution fails, retain the last passing playground. Reverting the automation to `e566641` restores the prior test suite.

## Evidence

- [x] Desktop keyboard and emulated touch passed on both distributions. All four saved modules matched the CLI, returned −22 for `diff(-17, 5)` and printed the same 12 bytes alongside `report()` returning 7.
- [x] Both denied requests, the obsolete module and both unreachable controls were detected. No physical handset was tested.

## CI Evidence Notes

Local checks through `2c03a36` passed `python3 tests/browser.py` (128 checks including the nine offline cases), `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (218 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (7 tests). Node also ran the saved examples and counterexamples. No remote CI run was requested.

## Changes Made

- `d9ba40a` shared the standalone download host. `d759e30` added the workflow, the focused runner and three controls. `2c03a36` checked keyboard exclusion, both network boundaries, console recovery and the interpreter result.
- `f4157bc` added [Lesson 87](../../../../docs/learning/phase-17.md#87--can-a-working-download-be-wrong), the verification report and four practice prompts with answers. [Five CFUNotes](../../../evidence/ADV-HOSTS-013.json) record additional experiments.
- This completes Phase 17. [ADV-STDLIB-001](ADV-STDLIB-001.md) starts Phase 18.

## Check for Understanding

1. In `Workflow.exercise` and `finish`, trace the console from 9 through `spin`, `report`, `triple` and Run. Which action replaces its dictionary?
2. In `run_case`, when should each distribution lose network access? Why compare request URLs with worker events, and what could a warm cache hide?
3. Why does `Workflow.repair` damage the library header? What would a long unknown word in the root fail to test?
4. In `Workflow.target`, how can Compile be visible but unreachable? How should a keyboard test return from the library dialog without forcing focus?
5. Why can a stale download pass `report()` and `diff(-17, 0)`? What does `check_bytes` establish about the module and why can different source formatting still pass?
6. Which additional tests on a physical phone would cover local file launch, the virtual keyboard and saving a module through the device's native UI?
