---
advance:
  id: "ADV-SYNTAX-005"
  title: "Extend the dictionary with typed defining words"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "core", "repl"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T12:45:18.640686325Z
  review_time_estimate_minutes: 55
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 28
  risk_flags: [public_api]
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

[Phase 8](../../../../docs/roadmap.md#phase-8) · [Current dictionary rules](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Depends on [ADV-WEB-009](ADV-WEB-009.md)

Let a kforth definition introduce a family of named words. Start with one parameterized body that specializes a checked integer literal at declaration time.

## Behavioral Change

A learner can define an adder once and use it to create add-two and add-ten. Both names resolve like ordinary earlier definitions and retain their own captured values.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-SYNTAX-005.
- [x] Write the proposed defining and invocation forms in `docs/tech-direction/prototype-contract.md`. Separate the name being declared, the literal parameter and the stack effect of the resulting word.
- [x] Represent a defining word and its uses in `src/syntax`. Keep source spans for the template and each invocation. Reject malformed parameters and ambiguous names.
- [x] In `src/checker`, specialize into ordinary checked definitions. Reuse lookup, earlier-word visibility, stack checks and ownership rules. Assign identities stable within a dictionary and retain origins for diagnostics.
- [x] Stage additions in `src/repl`. Check built-in, library and case-folded user collisions before publication. Bound retained source and generated entries and discard the entire tentative change on failure.

## Bug Fixes

None recorded.

## Risk + Rollback

If specialization shares a mutable parameter slot, creating add-ten could change add-two. Disable the defining form and use explicit colon definitions until independent capture is verified.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Check that applying add-two then add-ten to 5 gives 17. Compare the checked calls with handwritten equivalents and exercise both compiled and interpreted paths.
- [x] Attempt a duplicate with a different case, an unknown template and an invalid body. Check diagnostics and prove no partial names appear after rejection.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Three failing tests at b606593 preceded the [defining form](../../../../docs/tech-direction/prototype-contract.md#phase-8-defining-words). The checker specializes a typed body, retains both source sites and bounds generated entries and instructions.
- The [fixture](../../../../tests/fixtures/generated.kf) returned 17 on native, WASI, Node Wasm and in the session. All 135 Rust tests and strict Clippy passed. See the [CFUNotes](../../../evidence/ADV-SYNTAX-005.json).

## Check for Understanding

1. What would a single shared capture produce for `5 add-two add-ten`? Why clone checked instructions instead of substituting text?
2. Which spans identify the parameter value, the template and the generated name? Where is the body checked?
3. How can a duplicate ADD-TWO in a submission with a new sibling prove publication is atomic?
4. Why must a template that moves a borrowed buffer fail before anyone uses it?
5. What changes if one instruction is added to a 64-instruction body specialized 256 times?
