---
advance:
  id: "ADV-BACKEND-002"
  title: "Compile portable image words through Rust"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "core", "bindings", "checker"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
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

Run the same checked image pipeline in compiled native, browser Wasm and WASI programs. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

Programs can create and process images internally. The compiled probe exposes an integer and returns 178 on each target.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-BACKEND-002.
- [ ] Teach `src/backend/` to lower typed image locals, references, moves, clones, drops and all six operations.
- [ ] Embed the reviewed library source once as a private module only in programs that use the image type. Keep Cargo builds offline and generated paths independent of the checkout.
- [ ] Keep Image internal to the generated program. Reject any attempt to export images or references. Define the compiled failure path for an out-of-range read.

## Bug Fixes

None recorded.

## Risk + Rollback

A generated source path into the developer checkout could break isolated builds. A second filter implementation could drift.

Return a target diagnostic for programs using image operations before generating files. Keep ordinary builds working on all targets.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Inspect the emitted module and count explicit clone calls. Build away from the repository with offline Cargo and check no host imports in the generated browser module.
- [ ] Run the probe on all three hosts, trap an invalid coordinate and verify that an existing math package omits the image module.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- How is a single reviewed Rust implementation reused by a generated package?
- Why can the compiled probe run in a browser without a canvas or file permission?
