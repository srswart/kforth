---
advance:
  id: "ADV-SYNTAX-007"
  title: "Resolve qualified names and enforce module visibility"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "repl", "core", "hosts"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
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

[Phase 12](../../../../docs/roadmap.md#phase-12) · [Current name rules](../../../../docs/tech-direction/prototype-contract.md#phase-6a-names-and-comments) · Follows [ADV-CHECKER-015](ADV-CHECKER-015.md)

Organize words and user-defined types into namespaces with explicit rules for public and private names.

## Behavioral Change

A caller selects one of two exported words with the same local spelling. Private helpers are visible inside their own module. Existing unqualified programs still resolve as before.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-SYNTAX-007.
- [ ] Specify module boundaries, qualified lookup, case folding and collisions with existing Forth word names. Separate module visibility from host export names.
- [ ] Resolve types, words and execution tokens to stable definitions. Explain ambiguous references at the use site and identify each candidate.
- [ ] Trace a call from the source spelling to the chosen dictionary entry and contrast it with an inaccessible private word.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Changing lookup order can silently redirect a compiled call. Fall back to the current flat dictionary for existing source and withdraw qualified lookup if old calls change.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Resolve two public scale words that multiply by 2 and 3. For input 4 require 8 and 12, regardless of module order.
- [ ] Reject private access through direct calls and token lookup. Retest case variants and legacy punctuation names.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. What should the two scale calls leave if each receives 4 and the first result stays on the stack?
2. At what point can the checker replace a qualified spelling with a stable definition ID?
3. Why could asking for a private execution token bypass a visibility check limited to direct calls?
4. Should two modules declaring a type with the same name and fields accept each other’s values? Which Phase 11 rule applies?
