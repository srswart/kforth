---
advance:
  id: "ADV-STDLIB-005"
  title: "Publish collection algorithms and cross-host examples"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "hosts", "web"]
  started_at: "2026-12-19T13:09:07Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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
  status: in_progress
---

## Objective

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) · Follows [ADV-STDLIB-004](ADV-STDLIB-004.md)

Demonstrate composition of standard words with user-defined code and teach the costs of moves, loans and iteration.

## Behavioral Change

A learner can reduce a sequence and build a frequency table in ordinary kforth, then reuse both examples in the playground.

Proposed `Sequences::each-int` and `Sequences::fold-ints` accept checked quotation slots. The first returns the input owner. The second returns the accumulator. Compose `sum` from the fold. Use `reverse-strings` and `Maps::tally` to count owned tokens in first-seen order.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Add documented traversal and reduction words with checked callback effects. Provide a numeric sum and a word-frequency program under `examples/` with explicit imports.
- [ ] Exercise both programs through the terminal, browser REPL, native, WASI and both browser Wasm compilers. Add lessons and versioned practice cases with independent answers.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A convenience algorithm may hide a full clone or an unbounded traversal. Document costs and fall back to explicit bounded loops if a helper cannot preserve the limits.

## Evidence

- [ ] Sum 3, 7 and −2 to 8 and an empty sequence to 0. Count two equal UTF-8 keys and one distinct key on every supported route.
- [ ] Reject a callback with the wrong stack effect and a mutation of the collection being traversed. Check rollback after a failing callback.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What values does an accumulator starting at zero take after 3, 7 and −2?
2. How does a typed execution token let the checker validate a reduction step before traversal?
3. Why might an innocent-looking append inside a callback invalidate the current traversal?
4. How would you adapt the example to count byte lengths while preserving each source string?
