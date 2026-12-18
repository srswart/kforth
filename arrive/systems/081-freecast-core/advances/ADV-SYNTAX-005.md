---
advance:
  id: "ADV-SYNTAX-005"
  title: "Extend the dictionary with typed defining words"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "core", "repl"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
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
  status: planned
---

## Objective

[Phase 8](../../../../docs/roadmap.md#phase-8) · [Current dictionary rules](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Depends on [ADV-WEB-009](ADV-WEB-009.md)

Let a kforth definition introduce a family of named words. Start with one parameterized body that specializes a checked integer literal at declaration time.

## Behavioral Change

A learner can define an adder once and use it to create add-two and add-ten. Both names resolve like ordinary earlier definitions and retain their own captured values.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-SYNTAX-005.
- [ ] Write the proposed defining and invocation forms in `docs/tech-direction/prototype-contract.md`. Separate the name being declared, the literal parameter and the stack effect of the resulting word.
- [ ] Represent a defining word and its uses in `src/syntax`. Keep source spans for the template and each invocation. Reject malformed parameters and ambiguous names.
- [ ] In `src/checker`, specialize into ordinary checked definitions. Reuse lookup, earlier-word visibility, stack checks and ownership rules. Assign identities stable within a dictionary and retain origins for diagnostics.
- [ ] Stage additions in `src/repl`. Check built-in, library and case-folded user collisions before publication. Bound retained source and generated entries and discard the entire tentative change on failure.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

If specialization shares a mutable parameter slot, creating add-ten could change add-two. Disable the defining form and use explicit colon definitions until independent capture is verified.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Check that applying add-two then add-ten to 5 gives 17. Compare the checked calls with handwritten equivalents and exercise both compiled and interpreted paths.
- [ ] Attempt a duplicate with a different case, an unknown template and an invalid body. Check diagnostics and prove no partial names appear after rejection.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What would the two calls leave if both read the last parameter instead of their own values?
2. Which source locations should a diagnostic show when an error in one template appears in three generated definitions?
3. How would you prove that attempting to create ADD-TWO did not replace add-two in the console?
4. Why should a generated definition that moves a borrowed image use the same checker as a handwritten one?
