---
advance:
  id: "ADV-CHECKER-011"
  title: "Check execution tokens against the stack effect of their targets"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "backend", "repl"]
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

[Phase 8](../../../../docs/roadmap.md#phase-8) · [Current dictionary rules](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Depends on [ADV-SYNTAX-005](ADV-SYNTAX-005.md)

Make a word a stack value that can be selected and invoked while preserving the guarantees of a direct call.

## Behavioral Change

Quoting a known word pushes a typed token. Execution consumes the token and invokes one eligible target. An integer, a mismatched signature or a forbidden move is rejected before dispatch.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-011.
- [ ] Specify a quotation form and `execute`, including collisions with existing names. Start with earlier checked user definitions. Decide how tokens can be copied, stored and passed internally. Keep them out of scalar host exports.
- [ ] Represent target identity and stack effect in `src/checker`. Reuse direct-call checks for moves and loans. Only join alternatives with compatible effects and valid targets in the current dictionary.
- [ ] Implement checked dispatch in `src/runtime` and generate a closed set of calls in `src/backend`. Preserve call limits, diagnostics and result IDs. Never accept raw function addresses from source.
- [ ] Define how `src/repl` preserves token identity across dictionary growth and invalidates obsolete targets on reset or program replacement.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Dispatch by an unchecked dictionary index could call a word with a different ownership contract. Disable quotation and indirect calls together and keep direct dictionary lookup available.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Select increment or decrement using opposite flags. Starting at 41, verify 42 and 40 and compare with the direct calls. Verify that a generated adder can also be quoted.
- [ ] Reject an integer as a token, an unknown target, incompatible branch effects and an indirect move of a borrowed owner. Check that an old token cannot dispatch to a new word at a reused index.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. For a stack holding 7, 41 and a token for increment, which entries does execution consume and what remains?
2. Where should `src/checker` reject a choice between an integer transform and an image transform of the same arity?
3. How would you show that an indirect call cannot move a string while a reference to it remains live?
4. Why could a token become unsafe after reset even if the new dictionary contains a word with the same spelling?
