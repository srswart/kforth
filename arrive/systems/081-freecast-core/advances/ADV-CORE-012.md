---
advance:
  id: "ADV-CORE-012"
  title: "Integrate locked projects into the CLI and terminal"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "packages", "repl"]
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

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/repl-contract.md#project-libraries) · Follows [ADV-PACKAGES-003](ADV-PACKAGES-003.md)

Let learners create, inspect, update and use a local project with one dependency model across commands.

## Behavioral Change

The same manifest supplies libraries to check, build and the terminal REPL. Existing single-file and explicit-library commands remain usable.

The proposed commands are `project init DIR CALLER`, `project add DIR [--dependency] MANIFEST...`, `project lock DIR`, `project update DIR`, `project inspect DIR` and `project bundle DIR OUT`. Select `--project DIR` or `--bundle FILE --lock LOCK` for check, build or repl. Read the existing lock for every consumer. A project REPL starts with the caller's definitions and an empty stack. Test the tempting shortcut of attaching all locked files directly and then importing Base from a later prompt.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Specify proposed project selection, add, lock, inspect and bundle workflows. Define precedence or reject ambiguous combinations with `--lib`. Update the installer and help as needed.
- [ ] Route project sources through the same `src/driver` and session assembly paths. Demonstrate updating a dependency in one consumer while the other remains pinned.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Automatic discovery could change existing invocations. Require an explicit project choice initially and retain the current single-file paths.

## Evidence

- [ ] Build the two consumers for native, WASI and both Wasm targets. Get 20 and 4 from their entry points and reproduce each calculation in the terminal.
- [ ] Leave a stale lock, invoke a locked build and confirm failure without changing the lock, reporting a stale artifact or mutating the current session.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What result changes if the two scale calls in `difference` are reversed?
2. Which stage of `src/driver` should resolve files before invoking the checker?
3. Why should a read-only check avoid rewriting the lock when a local version appears?
4. How would you preserve an existing user's `--lib` workflow while adding project selection?
