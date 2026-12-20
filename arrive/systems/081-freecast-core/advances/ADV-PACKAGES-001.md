---
advance:
  id: "ADV-PACKAGES-001"
  title: "Define source package manifests and module ownership"
  system: "081-freecast-core"
  primary_component: "packages"
  components: ["packages", "syntax", "core"]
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

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-12-modules-and-libraries) · Follows [ADV-STDLIB-005](ADV-STDLIB-005.md)

Describe a reusable local kforth library with a version, source files, public modules and declared dependencies.

## Behavioral Change

A project can name the library it needs and receive a located error for an invalid manifest or ambiguous module.

Proposed format 1 uses a short line per declaration. The manifest names owned source files and the public modules expected from each exact dependency. An inspection example checks explicitly supplied manifests. Selection and locking follow in ADV-PACKAGES-002.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Write a versioned manifest specification and minimal examples for `Base`, `Double` and `Triple`. Separate package identity from the names used by `use:`.
- [ ] Parse manifests as data under `src/packages/`. Validate file ownership, normalized relative paths, compatible language versions and ASCII-folded module identities with `src/libraries.rs`.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A manifest could grant access to undeclared source. Restrict roots, reject path escapes and leave explicit library loading available.

## Evidence

- [ ] Load a valid local library and report its version, declared sources and public names. Confirm the same module calls work with explicit `--lib` files.
- [ ] Reject duplicate fields, an undeclared module, conflicting `Base` and `base` definitions and a file outside its package directory.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which public definitions must be visible for `4 Double::scale` to leave 8?
2. How does `src/libraries.rs` compare names and where does file ownership enter the new manifest check?
3. Why might a distinct package name still introduce an ambiguous word?
4. How would a package containing two modules declare which one its consumers can import?
