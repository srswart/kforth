---
advance:
  id: "ADV-REPL-004"
  title: "Separate committed program output from REPL feedback"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "checker", "runtime", "core", "web", "hosts", "backend"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T10:59:11.628594522Z
  review_time_estimate_minutes: 61
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 30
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

[Phase 6E](../../../../docs/roadmap.md#phase-6e) · [Output design](../../../../docs/tech-direction/phase-6.md#6e--console-output-and-a-standard-library-written-in-knotforth) · Depends on [ADV-WEB-008](ADV-WEB-008.md)

Give the terminal and browser a shared model for output, stack inspection and diagnostics. Start with proposed `EMIT`, `CR` and `.` primitives.

## Behavioral Change

Output from a successful submission appears once and in order. A failed submission discards tentative output along with tentative changes to the stack and dictionary.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-REPL-004.
- [x] Specify integer formatting, whitespace, character encoding and an output byte limit in `docs/tech-direction/repl-contract.md`. Test Unicode scalar values and invalid inputs.
- [x] Add checked effects and buffer output in `src/runtime` until `src/repl` commits. Report unsupported compiled output explicitly until the host adapter lands.
- [x] Route program text separately from prompts, echoed stacks and errors in `src/driver/terminal.rs` and `src/web/mod.rs`. Render untrusted output as plain text in the playground.

## Bug Fixes

None recorded.

## Risk + Rollback

A streaming write cannot be recalled when the interpreter later rejects the submission. Withdraw the output words and keep the previous console response format readable.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Check `65 emit cr` emits exactly A and a newline, consumes the code point and preserves a prefix. Verify multibyte characters and markup-like text in both consoles.
- [x] Emit A before a division by zero. Require no partial output, preserved session state and exactly one line on a successful retry. Test the output limit at and beyond its boundary.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Before implementation `6f02fa7` failed at `emit` in the checker and terminal. The [output contract](../../../../docs/tech-direction/repl-contract.md#program-output) covers UTF-8, signed integers, LF, the 8 KiB limit and the distinction between program text and the stack display.
- The interpreter now returns tentative output with the stack. The session commits both after all retention checks. A build using output reported the temporary unsupported-target diagnostic before the backend advance.
- Passed 116 Rust tests, strict Clippy and 41 browser suite checks, including literal markup, a full 8,192 bytes and offline touch emulation. [Experiments](../../../evidence/ADV-REPL-004.json) cover late image rejection and the terminal's exit status.

## Check for Understanding

1. For `99 65 emit -7 . cr`, what bytes does the terminal receive and what is left for `.s`?
2. Why would publishing the result of `runtime::evaluate` before `check_pixels` leak output even though the interpreter returned success?
3. How did the first failing terminal test still exit successfully, and which two streams should the test compare?
4. When does `2048 stars` fit and why does a preceding `32 emit` change the outcome? What output should a successful retry return?
5. How would you verify in `tests/browser.py` that a printed HTML tag cannot create a DOM element and that inspecting the stack never repeats the tag?
