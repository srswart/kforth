---
advance:
  id: "ADV-PACKAGES-002"
  title: "Resolve shared dependencies and lock exact sources"
  system: "081-freecast-core"
  primary_component: "packages"
  components: ["packages", "core"]
  started_at: "2026-12-19T13:10:00Z"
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

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-12-modules-and-libraries) · Follows [ADV-PACKAGES-001](ADV-PACKAGES-001.md)

Build a deterministic dependency graph and a reviewable lock file from a bounded set of local package versions.

## Behavioral Change

Clean builds use the same dependency contents and module order until an explicit update changes the selection.

Proposed exact and caret requirements select one version per package. Separate create, locked and update operations keep old selections stable when newer candidates appear. The lock records the exact manifest and source bytes with SHA-256.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Specify version constraints, tie breaking, transitive visibility and conflict messages. Resolve the diamond in `examples/library` with both consumer orders.
- [ ] Record exact versions, portable source identities, content digests and edges. Separate initial resolution, locked checks and explicit updates. Save changes atomically.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An implicit re-resolution could alter a program across machines. Fail closed on a stale lock and preserve the last valid file on update failure.

## Evidence

- [ ] Resolve `Double` and `Triple` to one compatible `Base`. Reverse discovery order and relocate the project. Require byte-identical locks and equivalent assembly.
- [ ] Reject incompatible version demands, cycles and changed locked bytes. Show both requesting paths and leave the previous lock intact.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. How many copies of `Base::Factor` should the two branches of the example graph share?
2. Where does version selection end and `libraries::assemble` begin?
3. Why could a lock containing absolute paths break a correct checkout on a second machine?
4. How would you test an update that changes a transitive dependency while leaving both direct versions fixed?
