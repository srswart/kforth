---
advance:
  id: "ADV-CORE-009"
  title: "Splice typed quotations through private helpers"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "checker", "syntax", "runtime", "backend", "repl"]
  started_at: "2026-12-18T14:58:22.450992285+00:00"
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-CHECKER-012](ADV-CHECKER-012.md)

Compose runtime behavior while keeping captures and host dictionaries separate.

## Behavioral Change

A template can apply an input fragment twice, with a checked effect at both sites.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CORE-009.
- [ ] Check code( effects and brace-delimited fragments, with isolated stacks and source spans.
- [ ] Bind splices to private calls. Preserve forward-reference checks, dictionary identities, output ABI, budgets and rollback.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Hidden helpers could shift retained token IDs. Disable code captures if dictionary growth changes a target.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Apply an increment twice, test a moved owner, and exercise a hidden runtime binding.
- [ ] Reject mismatched effects, unbalanced return stacks, escaping loans and impure staged calls.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. When does the fragment run?
2. Why give it a fresh frame?
3. What stops a loan from escaping?
4. How are retained token identities preserved?
