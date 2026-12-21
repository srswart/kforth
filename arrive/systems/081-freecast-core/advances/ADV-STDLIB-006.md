---
advance:
  id: "ADV-STDLIB-006"
  title: "Parse signed decimal bytes and return formatted integer text"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "wit", "runtime", "hosts"]
  started_at: "2026-12-21T12:18:13.898615+00:00"
  implementation_completed_at: 2026-12-21T13:17:33.163452+00:00
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: []
  evidence: ["tests:integration", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Give application code checked decimal conversion over bytes and an owned String result. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

## Behavioral Change

Run table-driven interpreter, native, wasm, wasm-direct and WASI assertions for zero, negatives, i32 endpoints, empty input, junk and overflow. Assert formatting yields a usable String and emits no output. Test round-trip and fixed expected spellings independently.

## Planned Implementation Tasks

- [x] Confirm the advance branch and inspect affected CFUNotes.
- [x] Define the accepted ASCII grammar, overflow and failure result, including the treatment of signs, whitespace and trailing bytes. Keep protocol-specific JSON rules in the application.
- [x] Prefer portable Text/Bytes library definitions. Add a reviewed primitive only if the existing vocabulary cannot implement the specified conversion with bounded work.
- [x] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Keep the new words opt-in through the library and retain existing printing and text operations.

## Evidence

- [x] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Implemented optional sign parsing and signed decimal formatting in `stdlib/text.kf`. The checked operations return an owned String or a ParsedDecimal record. [Walkthrough](../../../../docs/learning/cockpit.md) · [Answers, commands and observed results](../../../../docs/learning/cockpit-answers.md)

The combined branch scored 120 against `5fc0e31`. Review the language and portable library in `672f775` first. In `3f9b69f`, review the verification and publication paths in `src/repl/cockpit.rs` alongside the headless tests, then the keyboard frontend alongside the pseudo-terminal walkthrough. The CLI skipped immutable attestation because this checkout has no ARRIVE lock.

## Check for Understanding

1. Trace the input −2147483648 through the sign branch in `Text::decimal`. Which negation must be avoided?
2. What stack does `ParsedDecimal.*` produce for `"0"`, `"+"` and `"+007"`?
3. In `next-digit`, why does the magnitude −214748364 accept one final 8 but reject a 9?
4. Which fixed spelling assertion in `examples/ranges.kf` would catch a formatter and parser that shared the same sign mistake?
5. How should a JSON caller restrict the library grammar before accepting leading zeroes or plus signs?
