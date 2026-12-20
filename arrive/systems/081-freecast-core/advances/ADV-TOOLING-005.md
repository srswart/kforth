---
advance:
  id: "ADV-TOOLING-005"
  title: "Ship and verify a first editor integration"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "core", "hosts"]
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) · Follows [ADV-TOOLING-003](ADV-TOOLING-003.md), [ADV-TOOLING-004](ADV-TOOLING-004.md)

Complete the edit, diagnose, navigate, debug and repair workflow in one documented editor using the public protocols.

## Behavioral Change

A learner can install the tools, open an example project, find a loan error, repair it and step through the corrected word.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Provide a thin reference client under `editors/` with Zed as the first host. Document executable discovery, version checks, workspace trust and manual configuration for other clients.
- [ ] Package a reproducible local install and smoke test with `install.py` and `tests/installer.py`. Record protocol transcripts, one real editor walkthrough and an uninstall check.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A client could start code unexpectedly or require a specific editor. Keep launch explicit and make the optional integration removable without affecting the CLI.

## Evidence

- [ ] From a clean installation, fix a loan diagnostic, follow a library call, inspect both stacks at a breakpoint and finish with the same result as the CLI.
- [ ] Test a missing or incompatible server, an untrusted project and a cancelled debug session. Prove a second protocol client can connect without editor-specific extensions.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

In progress. Test whether a closed library definition can be reached from an unsaved caller. Compare opening a file with explicitly starting a checked debug session.

## Check for Understanding

1. When the debugger and terminal finish the same expression, which stack and output observations should agree?
2. Where does responsibility for finding the installed executable move from `install.py` to the editor client?
3. Why must opening a workspace for diagnostics never start a debug launch?
4. What minimal transcript could another editor replay to prove it supports kforth navigation and stepping?
