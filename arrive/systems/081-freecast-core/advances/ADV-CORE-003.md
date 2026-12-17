---
advance:
  id: "ADV-CORE-003"
  title: "Record CFUNote annotations for the prototype and future changes"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "syntax", "checker", "backend", "hosts"]
  started_at: "2026-12-17T11:01:57.972736402+00:00"
  implementation_completed_at: 2026-12-17T11:05:01.109430221Z
  review_time_estimate_minutes: 20
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 6
  risk_flags: []
  evidence: [docs:updated, enablement:artifact]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: enablement
  facets: [software]
  work_products: [documentation]
  status: complete
---

## Objective

Preserve decisions, assumptions and failed experiments that a developer reading the first two phases would otherwise have to rediscover.

## Outcome

Reviewed the six implementation advances at `57f31b3`. Five passages warranted agent notes. The first CLI advance, ADV-CORE-001, already describes its behavior and failure cases in the tests and advance. The [agent workflow](../../../../AGENTS.md) now calls for a CFUNote check on every change. ARRIVE questions remain in the advances.

| Source advance | Passage | Kind | Basis |
| --- | --- | --- | --- |
| ADV-SYNTAX-001 | [Original input and byte offsets](../../../../src/syntax/mod.rs#L35) | coupled | reasoned |
| ADV-CHECKER-001 | [Result type and stack height](../../../../src/checker/mod.rs#L178) | assumption | reasoned |
| ADV-BACKEND-001 | [Nested Cargo workspace](../../../../src/backend/mod.rs#L69) | keep | observed |
| ADV-CORE-002 | [Output directory isolation](../../../../src/driver/build/mod.rs#L40) | keep | observed |
| ADV-HOSTS-001 | [Wasmtime cache permissions](../../../../tests/hosts.py#L46) | tried | observed |

## Planned Work

- [x] Confirm the work branch and check the bundled utility and installed skills.
- [x] Review the first six advances and test claims about build isolation.
- [x] Import selected claims as agent notes and verify their anchors and provenance.
- [x] Document the workflow for future agents and check the import in an isolated clone.

## Bug Fixes

No compiler changes.

## Risk + Rollback

A fresh clone may lack local Git notes. Replaying an old import against changed files could make obsolete claims appear current. Preserve the reviewed revision with the import data. If needed, withdraw affected notes by ID through CFUNote and revert the workflow changes separately.

## Evidence

- [x] Check the import results, status, duplicate handling and links to the source advances.
- [x] Validate the ARRIVE plan and artifacts.

The [import record](../../../evidence/ADV-CORE-003.json) preserves the claims and their original advance links. CFUNote 0.1.0 reported five current, unconfirmed agent notes, zero stale or lost and no rejected entries. A second import skipped all five. The [documented setup](../../../../docs/development.md#cfunote) and import reproduced those results in an isolated clone without a notes ref.

## Experiments

- **Nested workspace.** In a scratch Cargo workspace with no members, removed the generated manifest’s empty workspace table. Cargo 1.100.1 rejected the nested package with exit 101. Restoring the table let the build succeed.
- **Shared output.** Built two copies of the generated math package with inputs (3, 4) and (4, 4) under a shared `CARGO_TARGET_DIR`. Reopening the first path produced 64. With per-package target directories the first path still produced 49.
- **Wasmtime.** The initial Phase 2 run failed with a read-only cache. Reproduced a cache failure with an unusable `XDG_CACHE_HOME` and verified the same module printed 49 with writable storage.

## CI Evidence Notes

Local verification only. No production code changed. The checkout lacks the ruleset bundle and lock for formal ARRIVE rule evaluation and attestation.

## Changes Made

### 2026-12-17

- Selected the version 2 annotation skill and verified the Linux archive checksums.
- Imported five notes with `--agent` and saved the inputs under `arrive/evidence/`. No remote synchronization or human affirmation took place.
- Added `AGENTS.md`, documented setup in `docs/development.md` and linked the advance from the plan and solution intent.

## Check for Understanding

- Why would enabling String results invalidate the existing stack height check as a proof of type correctness?
- How do the workspace table and the target directory override protect two different aspects of a generated package?
- Why can a fresh clone contain the import record without any current notes? What would be lost when reconstructing them?
