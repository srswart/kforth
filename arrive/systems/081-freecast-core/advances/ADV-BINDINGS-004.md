---
advance:
  id: "ADV-BINDINGS-004"
  title: "Supply portable implementations of reviewed crate bindings"
  system: "081-freecast-core"
  primary_component: "bindings"
  components: ["bindings", "backend", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 110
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/rust-bindings.md) · Follows [ADV-BACKEND-012](ADV-BACKEND-012.md)

Make approved checksum and image operations available without running Cargo during direct builds.

## Behavioral Change

An offline direct build can execute the reviewed bindings while keeping the compiled browser interface self-contained.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Inventory `src/bindings` and compare checked effects, limits and errors. Document how audited helper code is built, versioned, licensed and included only when referenced.
- [ ] Link or lower the reviewed operations and test byte representation, image ownership and failure cleanup. Fail explicitly on an unknown binding.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A helper update could drift from its Rust source. Pin provenance and disable that binding until reference fixtures agree again.

## Evidence

- [ ] Match `ascii() = -873187034`, `empty() = 0`, the UTF-8 checksum and `image_probe() = 178`. Verify a direct build without Cargo or network access.
- [ ] Check an invalid pixel access, a subsequent clean call and an unapproved binding. Inspect module imports and verify integer-only artifacts omit helpers.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which value remains after `"123456789" string & crc32 drop & len nip`?
2. Where do the signed cell and original UTF-8 bytes meet in `examples/checksum.kf`?
3. How would a host import accidentally break an otherwise correct offline image module?
4. Which tests should a newly reviewed crate pass before its words become portable?
