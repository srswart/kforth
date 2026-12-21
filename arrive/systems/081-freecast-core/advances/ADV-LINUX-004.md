---
advance:
  id: "ADV-LINUX-004"
  title: "Emit GNU/Linux AArch64 integer commands"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "arm64", "backend", "core"]
  started_at: "2026-12-21T19:14:26.741419+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 45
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

Expose the proposed arm64-linux-direct build target on matching AArch64 GNU/Linux hosts.

Depends on [ADV-LINUX-003](ADV-LINUX-003.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Factor the Darwin assembler conventions at their emit sites and select the ELF spellings, sections and position-independent relocations. Reuse existing AArch64 arithmetic, frames, calls, branches and checked stack moves. Connect byte output and language failure reporting to the command entry. Route file, library, project and verified bundles through the common frontend. Test help, unsupported reachable words and wrong-host diagnostics.

## Acceptance and evidence

Run the command smoke on native AArch64. Inspect ELF64 AArch64 and call a nested word with live locals and hidden prefix depth. Require a literal/table address to resolve after relocation. Re-run the same Mac fixtures to detect Darwin regressions.

## Risk and rollback

Gate AArch64 dispatch on the integer suite and retain the previous Mac lowering for any unqualified emission change.

## Check for Understanding

1. Which Darwin symbol or section spelling would fail at the Linux link?
2. What lives across a nested call in frame.rs?
3. Where does a staged addition become an ordinary checked operation?
4. How would you detect a build that silently selected Rust native?
