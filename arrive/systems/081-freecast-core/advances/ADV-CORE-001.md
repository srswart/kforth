---
advance:
  id: "ADV-CORE-001"
  title: "TODO: core"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core"]
  started_at: "2026-12-13T09:18:38.600582+00:00"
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
  status: planned
---

## Objective

TODO: define objective

## Behavioral Change

After this advance:
- TODO: define behavioral outcome

## Planned Implementation Tasks

- [ ] branch: create or confirm feature branch for this advance
- [ ] tidy: preparatory refactoring (no behavior change)
- [ ] test: add/adjust tests describing expected behavior
- [ ] feat/fix: implement minimal changes to pass tests

## Bug Fixes

- [ ] None yet

## Risk + Rollback

- Risk: TODO
- Rollback: TODO

## Evidence

- [ ] tidy:preparatory
- [ ] tdd:red-green
- [ ] tests:unit

## CI Evidence Notes

- If CI jobs are enabled, link pipeline evidence (`ci:passed`) from PR/MR and default-branch runs.
- If CI jobs are temporarily disabled, run checks externally before merge:
  - `arrive pr check --strict --json`
  - `arrive evidence record --advance <ADV-ID> --status passed` (include provider/run metadata when available)
  - Optional combined flow when provider lookup is available:
    - `arrive pr check --provider-status --advance <ADV-ID> --record-ci-evidence --json`

## Changes Made

### 2026-12-13 - <commit-prefix>: <summary>
- <file>: <what changed>

