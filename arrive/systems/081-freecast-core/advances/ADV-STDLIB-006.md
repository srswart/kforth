---
advance:
  id: "ADV-STDLIB-006"
  title: "Parse signed decimal bytes and return formatted integer text"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "wit", "runtime", "hosts"]
  started_at: "2026-12-21T12:18:13.898615+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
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

Give application code checked decimal conversion over bytes and an owned String result. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

## Behavioral Change

Run table-driven interpreter, native, wasm, wasm-direct and WASI assertions for zero, negatives, i32 endpoints, empty input, junk and overflow. Assert formatting yields a usable String and emits no output. Test round-trip and fixed expected spellings independently.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Define the accepted ASCII grammar, overflow and failure result, including the treatment of signs, whitespace and trailing bytes. Keep protocol-specific JSON rules in the application.
- [ ] Prefer portable Text/Bytes library definitions. Add a reviewed primitive only if the existing vocabulary cannot implement the specified conversion with bounded work.
- [ ] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Keep the new words opt-in through the library and retain existing printing and text operations.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. Why can a successful print test miss a missing String result?
2. What result distinguishes invalid text from a parsed zero?
3. Which case breaks an implementation that negates i32::MIN before formatting?
4. How would a JSON caller enforce a stricter grammar than the library?
