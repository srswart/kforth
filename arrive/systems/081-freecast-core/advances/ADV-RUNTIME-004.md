---
advance:
  id: "ADV-RUNTIME-004"
  title: "Interpret only the chosen branch and preserve session state"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "repl", "hosts", "core"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T07:38:31.551702797Z
  review_time_estimate_minutes: 28
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 11
  risk_flags: []
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e]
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

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-CHECKER-008](ADV-CHECKER-008.md)

Execute the checked branch mappings in `src/runtime` while preserving the caller prefix, work limits and interactive rollback.

## Behavioral Change

Zero takes the false arm. Nonzero flags select the true arm. A fault in a skipped arm has no runtime effect. A selected fault cancels the entire submission.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-RUNTIME-004.
- [x] Use checked value IDs to select the taken arm and move its results into the continuation without implicitly cloning owners.
- [x] Carry the active frame height and charge executed work to the existing budget. Handle nested blocks without resetting limits.
- [x] Exercise definitions, expressions and committed state through `src/repl` and the real terminal.

## Bug Fixes

None recorded.

## Risk + Rollback

Eager evaluation could mutate a resource or exhaust the budget on an untaken path. Disable conditional execution in the interpreter while retaining the checked representation.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Run `77 0 IF 1 0 / ELSE 7 THEN` and expect `[ 77, 7 ]`. Change the flag to 2 and require a division error with the earlier session intact.
- [x] Check nested `depth` queries and a skipped image mutation. Use an actual pixel read to verify rollback after a selected mutation faults.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Five runtime, session and terminal cases failed at `fb55d28`. The checker caught unequal heights in the first budget fixture. Adding an integer after the skipped drop made the work test meaningful. The full Rust suite passed.
- `Machine::run` jumps over skipped instructions. `store` respects source IDs after gaps. Pointer identity survives conditional swaps and a selected error after invert restores the original pixel and dictionary.
- The [budget experiment](../../../evidence/ADV-RUNTIME-004.json) exercised 16,384 and 32,768 calls.

## Check for Understanding

1. Which operations execute in `77 0 IF 1 0 / ELSE 7 THEN`, and which values survive?
2. Why does `store` need an explicit slot ID for the remainder in `17 5 0 IF 8 drop THEN /mod`?
3. How can the runtime test distinguish a moved sample image from a duplicate with exactly the same pixel values?
4. What do changing the flag and doubling the calls in the image budget experiment each test?
5. Where does `Session::run` keep the old dictionary while a chosen arm of the replacement program is failing?
