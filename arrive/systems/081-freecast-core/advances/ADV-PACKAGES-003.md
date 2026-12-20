---
advance:
  id: "ADV-PACKAGES-003"
  title: "Bundle and verify portable offline dependencies"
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

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/repl-contract.md#project-libraries) · Follows [ADV-PACKAGES-002](ADV-PACKAGES-002.md)

Transport a locked project and its source closure between hosts without running install scripts or consulting a registry.

## Behavioral Change

A learner can move a project to a clean machine, verify its contents and see a useful error when a source is missing or changed.

Proposed format 1 carries a caller, the canonical lock, and the exact manifests and files of the selected packages. Import into a fresh snapshot and verify the supplied lock before making the project available.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Specify deterministic entry order, encoding, size limits and the trust boundary of the supplied lock. Reuse the resolver to enumerate the precise source closure.
- [ ] Implement bounded export and import in memory. Verify against the expected lock before activation and reject duplicate, absolute, escaping or linked entries.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An invalid bundle could replace working files. Stage validation separately and keep the current project intact on every error.

## Evidence

- [ ] Produce identical bundles in two relocated checkouts. Reopen on a clean host with an empty cache and verify the dependency list offline.
- [ ] Modify one byte, omit a transitive module, include a parent path and exceed a size bound. Reject each independently before publishing files.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which source files are needed to run `combined(4)` on a machine with an empty cache?
2. Where should a bundle reader verify entry names relative to the package root?
3. Why does a matching digest inside an untrusted bundle alone fail to establish who published it?
4. How would you prove that an unrelated local file never entered the exported bundle?
