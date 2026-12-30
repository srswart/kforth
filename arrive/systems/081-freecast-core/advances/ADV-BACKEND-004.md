---
advance:
  id: "ADV-BACKEND-004"
  title: "Carry program text across native, WASI and browser boundaries"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "core", "hosts", "runtime", "web"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T11:02:44.282948966Z
  review_time_estimate_minutes: 52
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 26
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 6E](../../../../docs/roadmap.md#phase-6e) · [Output design](../../../../docs/tech-direction/phase-6.md#6e--console-output-and-a-standard-library-written-in-knotforth) · Depends on [ADV-REPL-004](ADV-REPL-004.md)

Compile output words with a portable interface and preserve the existing result convention for programs without output.

## Behavioral Change

Native and WASI commands produce predictable bytes. Browser callers can collect the output of a call independently of its scalar result and of earlier calls.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-BACKEND-004.
- [x] Document the boundary between program text and the command result. Choose a bounded browser transfer mechanism that preserves integer exports and compatibility for pure programs.
- [x] Lower writes and successful publication in `src/backend/mod.rs`. Define buffer ownership, behavior on traps and reset between calls.
- [x] Extend `tests/hosts.py` to verify output bytes, return values and failure diagnostics separately, including the existing no-output fixtures.

## Bug Fixes

None recorded.

## Risk + Rollback

One reused buffer could expose stale output or a memory view invalidated by Wasm growth. Disable text-emitting builds on unsupported targets and preserve the original pure scalar interface.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Use a word that emits A and a newline and returns 7. Check program text and numeric result on every compiled target. Keep the math example’s exact output unchanged.
- [x] Make a browser call trap after writing, then call again in the same instance. Require no leaked bytes. Verify isolation in a second instance.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- The generation test at `0912353` reproduced the temporary rejection of output. Added shared formatting, a [command wrapper](../../../../src/backend/command.rs) and a [Wasm publication boundary](../../../../src/backend/output.rs) without imports. See the [host contract](../../../../docs/tech-direction/prototype-contract.md#phase-6e-output).
- Passed 117 Rust tests, strict Clippy and 51 host checks. Native and WASI produced `41 0a` and a separate result of 7. Both also rejected the division after writing with empty stdout. Pure math still prints `49` plus LF.
- Browser tests covered UTF-8, memory growth, traps, retries and a second instance. The [experiments](../../../evidence/ADV-BACKEND-004.json) prompted an additional silent call immediately after a trap. The command wrapper was extracted and rechecked on both command hosts.

## Check for Understanding

1. Where do `41 0a` and the result of 7 travel when running `tests/fixtures/output.kf` on each compiled target?
2. Which part of the generated Rust preserves a pure program’s original result line and export names?
3. After a trapping write, why must `start_output` also clear the unpublished buffer? Which two calls distinguish that bug from a stale result?
4. How could `scalar(65279)` produce three bytes and appear empty in JavaScript? What happens to a saved view after `memory.grow(1)`?
5. Where in the generated code does a mutable borrow end before an output error can trap, and why does that matter for retrying in the same instance?
