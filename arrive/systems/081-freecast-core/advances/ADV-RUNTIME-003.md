---
advance:
  id: "ADV-RUNTIME-003"
  title: "Execute Forth comparisons, flags and bit operations"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "bindings", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T04:53:51.871724991+00:00"
  implementation_completed_at: 2026-12-18T05:03:21.013432047Z
  review_time_estimate_minutes: 57
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 29
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e]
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

Make predicates and bit fields useful with the existing i32 stack and image vocabulary. See the [Phase 6B contract](../../../../docs/tech-direction/prototype-contract.md#phase-6b-integers-and-flags).

## Behavioral Change

Comparisons produce full-cell masks. Integer and borrowed-image inversion resolve by type. Invalid shifts fail at runtime.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-RUNTIME-003.
- [x] Check signed, unsigned and zero comparisons and range limits.
- [x] Add bit operations with explicit count handling.
- [x] Show both uses of invert in one dictionary entry.

## Bug Fixes

None recorded.

## Risk + Rollback

A boolean encoded as 1 loses bits when used as a mask. An ambiguous name could allow an unchecked image write.

Remove the new numeric variants and restore the image-only dictionary description.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Exercise true and false outcomes, signed boundaries, borrowed resources and rejected shift counts.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Separated unary and binary operations from the interpreter loop and emitter. The 76 existing tests passed after this tidy.
- Five new checks failed on missing words and integer inversion. The completed workspace passed 81 tests, formatting and strict Clippy.
- Extended the contract and dictionary with 22 new words plus numeric inversion. Verified a native numeric-only program without the image library. Saved two observations under arrive/evidence/ADV-RUNTIME-003.json.

## Check for Understanding

- Why does the conversion in src/backend/mod.rs negate Rust's integer representation of a boolean? Predict `2 3 < 42 and` without that step.
- In src/checker/mod.rs, which stack position selects an overload of `invert`? Trace the borrow through `sample & 42 invert drop width nip`.
- Compare `-1 1 rshift` with `-1 2/`. Which operation first reinterprets a signed input as unsigned?
- Why does `0 -2 2 within` succeed and `2 -2 2 within` fail? Explain the wrapping differences used in src/runtime/mod.rs.
- Which state does tests/terminal.rs verify after a shift by 32? How would you extend it to a negative count?
