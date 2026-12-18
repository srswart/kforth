---
advance:
  id: "ADV-CHECKER-014"
  title: "Define named records and check ownership of their fields"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: 2026-12-18T16:22:07.835393222Z
  review_time_estimate_minutes: 112
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 64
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

[Phase 11](../../../../docs/roadmap.md#phase-11) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Follows [ADV-WEB-011](ADV-WEB-011.md)

Let a program name a collection of fields and pass it as one typed stack value.

## Behavioral Change

A caller can construct a point from two integers, pass it to a word and read back the coordinates. Two types with the same field layout keep distinct identities.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-014.
- [x] Specify declaration, construction and field access with explicit stack effects. Diagnose unknown fields and duplicate names at their source locations.
- [x] Check moves and outstanding loans when constructing, using or dropping a record. Derive copy permission from every field. Implement the checked operations in the interpreter and Rust emitter.
- [x] Document the stack before and after construction. Contrast a point with a record that owns a string.

## Bug Fixes

None recorded.

## Risk + Rollback

Treating equal layouts as equal types could accept a size where a point is required. Keep record support isolated from existing scalar rules and withdraw the new forms if identity checks fail.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Pack x = 3 and y = 7, then compute 10x + y. Expect 37 on each portable path. Reject a size with the same layout.
- [x] Reject copying a record containing a string and moving a borrowed field into a record. Check that the original owner survives a rejected submission.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On `work` the five initial tests in ceffa9b failed on record syntax. With 54d8fef all seven record tests passed. Also checked the existing workspace suite, formatting and Clippy.
- [The example](../../../../examples/records.kf) returned 37 on native, WASI, compiled browser Wasm, the terminal and the offline Wasm REPL. The browser exports also returned 73, −12, 40 and 3 for alternate probes.
- Ran [lessons 41 and 42](../../../../docs/learning/phase-11.md). See the [two dictionary notes](../../../evidence/ADV-CHECKER-014.json) for interactive behavior.

## Check for Understanding

1. After `99 3 7 Point` in `examples/records.kf`, how do the two field operations in `digits` preserve the 99?
2. Why would inserting generated projection entries directly into `Session.words` break the saved token test in `tests/records.rs`?
3. Why can `& Label.at` read a point when `& Label.text` cannot return a string? How could the caller take both fields?
4. Why does a signature using a previous record require type information before `Session::evaluate` rechecks the dictionary?
5. Which change to the storage limit tests would detect a buffer hidden inside two nested records?
