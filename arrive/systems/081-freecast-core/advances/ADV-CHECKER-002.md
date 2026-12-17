---
advance:
  id: "ADV-CHECKER-002"
  title: "Thread owned strings through words and require explicit cloning"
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

Test whether ordinary Forth composition can transfer a Rust String without accidental copies.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#acceptance-cases).

## Behavioral Change

After this advance:

- A word can take an owned string, append text and return ownership. A clone can be changed and destroyed independently.
- The checker rejects dup on an owner, use after consumption and owned values at the browser boundary. Only static text and integers are copyable.

## Planned Implementation Tasks

- [ ] Create or confirm the feature branch for ADV-CHECKER-002.
- [ ] Separate copy eligibility from the stack shuffle logic in src/checker/.
- [ ] Test greet, clone independence, explicit drop, a second drop on an empty stack and an illegal String export before adding support.
- [ ] Add literal text, string, append, clone and ownership transfer at calls to the checker and src/backend/. Escape data as Rust literals.
- [ ] In tests/ build a word that constructs, appends and drops a string before returning an integer on every host. Verify returned text directly in a generated Rust unit test.

## Bug Fixes

No defects recorded.

## Risk + Rollback

An implicit clone could hide an invalid second use. An unescaped literal could alter the generated source.

Reject owned string operations again in the checker and revert their Rust mappings while retaining arithmetic.

## Evidence

- [ ] Record preparatory tidying separately or explain why none was needed.
- [ ] Capture the failing test and its passing rerun with the implementation.
- [ ] Check that greet produces Hi! and a separately modified clone leaves the original unchanged.
- [ ] Inspect generated moves and drops, verify rejected cases never call Cargo and rerun the three-host suite.

## CI Evidence Notes

Attach the CI run or record external results with `arrive evidence record` after `arrive pr check --strict`.

## Changes Made

Implementation pending.

## Check for Understanding

- How does src/checker/ distinguish dup on static text from dup on an owner?
- Where in src/backend/ is the allocation transferred to greet without cloning?
