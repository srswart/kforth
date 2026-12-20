---
advance:
  id: "ADV-TOOLING-003"
  title: "Expose stack effects, visible completions and definitions"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "checker", "packages", "syntax", "core", "repl"]
  started_at: "2026-12-19T13:11:00Z"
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-12-modules-and-libraries) · Follows [ADV-TOOLING-002](ADV-TOOLING-002.md)

Teach users what a word consumes, who owns the result and which definition a call reaches.

## Behavioral Change

Hover displays the resolved stack effect and ownership constraints. Completion respects visibility and definition lookup follows module qualifications.

Trace two calls spelled `scale` and two spelled `keep`. Check whether the same short spelling implies the same destination, whether the same destination implies the same effect, and what a caller can know before a whole file checks.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Expose resolved identities and scope snapshots from the checker. Distinguish built-ins, imports, concrete generic calls and generated words with multiple origins.
- [ ] Serve hover, completion and go-to-definition using the current revision. Report ambiguity and incomplete input honestly. Cover shadowed and inaccessible names.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Guessing from spelling can send users to the wrong definition. Suppress unresolved suggestions and fall back to a declared signature when specialization is unavailable.

## Evidence

- [ ] Navigate from both `scale` calls in `examples/library/combined.kf` to the proper files and show their effects. Show the borrow requirement of `len` and the concrete type of `keep`.
- [ ] Exclude private `factor` from external completion. Test a local shadow, an ambiguous import and an earlier reference whose original binding must survive.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What is on the stack after `dup Double::scale` when the caller supplied 4?
2. Where should the language service obtain the identity of a call that predates a local definition?
3. Why is matching the last occurrence of the name `scale` unreliable?
4. What should a hover explain when the same generic word receives an integer and an owned label?
