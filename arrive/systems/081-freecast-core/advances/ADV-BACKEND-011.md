---
advance:
  id: "ADV-BACKEND-011"
  title: "Implement per-instance cells, owned buffers and rollback"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 120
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/storage.md) · Follows [ADV-BACKEND-009](ADV-BACKEND-009.md)

Give direct modules typed storage with the same bounds, ownership transfers and failed-call semantics as the reference.

## Behavioral Change

Repeated calls observe successful writes. A trap restores the last committed cells and buffers in that instance.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Specify the private memory layout, reserved regions, checked offset arithmetic and allocation limits. Test aliasing locations and moving buffers in `tests/storage.rs`.
- [ ] Lower declarations, reads, writes and take/replace operations. Stage updates so a Wasm trap cannot commit them. Reclaim temporary storage on re-entry.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A trap can bypass cleanup instructions. Gate storage support on repeated failed calls and restore rejection of these declarations if state leaks.

## Evidence

- [ ] Run `checksum`, `first` and `last` in `examples/storage.kf` for 10, 1 and 4. Check independent state in a second instance.
- [ ] In `tests/fixtures/retained.kf` require `observe() = 300` initially, `update(0) = 404`, a trap on `update(4)` and another 404 on observation. Test allocation exhaustion.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Why does `update(0)` leave a 4 in byte three even though its argument is zero?
2. Which instructions in `examples/storage.kf` remove the buffer from its slot and restore it?
3. Why is postponing the cell update alone insufficient after a failed byte write?
4. How would two Wasm instances expose a mistakenly shared store?
