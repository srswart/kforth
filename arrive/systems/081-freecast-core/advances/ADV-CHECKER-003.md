---
advance:
  id: "ADV-CHECKER-003"
  title: "Check local borrows and run the text example on all hosts"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "backend", "hosts"]
  started_at: "2026-12-17T10:22:06Z"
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

Let a program use temporary references safely even when stack shuffles separate a borrow from its owner.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#acceptance-cases).

## Behavioral Change

After this advance:

- Shared loans can coexist. Exclusive access requires all prior loans to end. Moving or destroying a borrowed owner fails at the offending word with the loan site.
- The complete text.kf returns 4 everywhere. Reference escape and conflicting borrows fail before Cargo runs.

## Planned Implementation Tasks

- [ ] Create or confirm the feature branch for ADV-CHECKER-003.
- [ ] Keep resource identity independent of stack position in src/checker/.
- [ ] Test both loan orders, two outstanding shared loans, moves through a call, reference escape, explicit reference drop and reuse after release.
- [ ] Implement &, &mut, push and len. Track active loan spans per owner. Emit Rust references and checked length conversion in src/backend/.
- [ ] Add examples/text.kf and extend tests/ to run the full acceptance table and both milestone programs. Verify that dropping the final loan allows mutation.

## Bug Fixes

No defects recorded.

## Risk + Rollback

Tracking positions or ending all loans after one reference is consumed could allow premature destruction. Rust may shorten unused lifetimes beyond kforth rules.

Disable borrowing words and remove their lowering together. Retain the ownership-threading tests and keep the prototype milestone open.

## Evidence

- [ ] Record preparatory tidying separately or explain why none was needed.
- [ ] Capture the failing test and its passing rerun with the implementation.
- [ ] Record negative diagnostics with both source sites and confirm the compiler rejects each case independently of rustc.
- [ ] Run math and text on all hosts and record 49 and 4 respectively. Check the UTF-8 case returns 2.
- [ ] Inspect emitted Rust for ordinary references, no hidden clone and no unsafe aliasing workaround.

## CI Evidence Notes

Attach the CI run or record external results with `arrive evidence record` after `arrive pr check --strict`.

## Changes Made

Implementation pending.

## Check for Understanding

- Why does the second drop in the two-shared-loan failure still conflict?
- Which test in tests/ proves that a loan can end before the owner leaves the stack?
