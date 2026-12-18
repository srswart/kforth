---
advance:
  id: "ADV-REPL-004"
  title: "Separate committed program output from REPL feedback"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "checker", "runtime", "core", "web", "hosts", "backend"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

[Phase 6E](../../../../docs/roadmap.md#phase-6e) · [Output design](../../../../docs/tech-direction/phase-6.md#6e--console-output-and-a-standard-library-written-in-kforth) · Depends on [ADV-WEB-008](ADV-WEB-008.md)

Give the terminal and browser a shared model for output, stack inspection and diagnostics. Start with proposed `EMIT`, `CR` and `.` primitives.

## Behavioral Change

Output from a successful submission appears once and in order. A failed submission discards tentative output along with tentative changes to the stack and dictionary.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-REPL-004.
- [ ] Specify integer formatting, whitespace, character encoding and an output byte limit in `docs/tech-direction/repl-contract.md`. Test Unicode scalar values and invalid inputs.
- [ ] Add checked effects and buffer output in `src/runtime` until `src/repl` commits. Report unsupported compiled output explicitly until the host adapter lands.
- [ ] Route program text separately from prompts, echoed stacks and errors in `src/driver/terminal.rs` and `src/web/mod.rs`. Render untrusted output as plain text in the playground.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A streaming write cannot be recalled when the interpreter later rejects the submission. Withdraw the output words and keep the previous console response format readable.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Check `65 emit cr` emits exactly A and a newline, consumes the code point and preserves a prefix. Verify multibyte characters and markup-like text in both consoles.
- [ ] Emit A before a division by zero. Require no partial output, preserved session state and exactly one line on a successful retry. Test the output limit at and beyond its boundary.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which value remains after `99 65 emit` and which character is printed?
2. Where in `src/repl` is it too early to publish a buffered line?
3. Why can the same stack transcript and process status hide an output failure in `tests/terminal.rs`?
4. How should a multibyte character at the byte limit affect the next submission?
