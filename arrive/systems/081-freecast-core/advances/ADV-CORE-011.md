---
advance:
  id: "ADV-CORE-011"
  title: "Install and verify the kforth command outside a checkout"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "hosts"]
  started_at: "2026-12-19T12:08:00.762506790+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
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
  work_products: [production_code, test_automation]
  practices:
    tidy_first:
      status: not_applicable
      rationale: New standalone installer with no existing installation code to restructure.
    tdd:
      status: applied
    automation_control_validation:
      status: applied
  status: in_progress
---

## Objective

Run the CLI from a user's own project after installing from a checkout or a prepared binary package. Keep the [host build contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) intact.

## Behavioral Change

Install a verified executable in a user-selected bin directory. Identify its version and let users repeat, update or remove a managed installation. Keep unrelated files and shell settings untouched.

## Planned Implementation Tasks

- [x] Confirm branch `work` and check for existing installers.
- [x] Confirm that the new entry point needs no preparatory refactoring.
- [ ] Exercise missing tooling, first install, failures, upgrades and removal.
- [ ] Implement the installer and report the version compiled into the binary.
- [ ] Document and verify installation from a fresh directory.

## Bug Fixes

No existing defects recorded.

## Risk + Rollback

An update or uninstall could damage another tool with the same name. Match the installed bytes to a local receipt and refuse ambiguous destinations. Remove the managed copy with the same installer before reverting the change.

## Evidence

- [ ] Exercise the installed binary with and without the Rust toolchain.
- [ ] Try a damaged package and verify that the working installation survives.

## CI Evidence Notes

Local verification pending.

## Changes Made

### 2026-12-19

- Mapped the installer and root guide to the core component.

## Check for Understanding

1. What stack should `3 4 + dup *` leave in the installed REPL?
2. How does `install.py` find the executable when Cargo has a custom target directory?
3. Which installed commands still work with an empty executable search path? Trace the first external process in `src/driver/build/mod.rs`.
4. Why would an installer that trusts a matching filename delete another program? Try the replacement control in `tests/installer.py`.
5. What happens to the old command when a new package cannot start on this CPU?
