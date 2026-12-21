---
advance:
  id: "ADV-LINUX-004"
  title: "Emit GNU/Linux AArch64 integer commands"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "arm64", "backend", "core"]
  started_at: "2026-12-21T19:14:26.741419+00:00"
  implementation_completed_at: "2026-12-21T19:37:40.385716+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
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

## Observed result

The AArch64 emitter shares arithmetic and frame layout with Darwin. Linux relocations, external symbols, literal storage and tables of pointers use ELF syntax. Nested calls, large frames, both quotation choices and copied ARM64 commands passed in the native Linux guest. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [src/backend/arm64_macos/assembly.rs](../../../../src/backend/arm64_macos/assembly.rs) and the linked evidence.

1. Trace the address of a record helper from the pointer table into an indirect call. Which section contains that relocated pointer?
2. Predict the two observed outputs when direct-records selects each same-effect quotation.
3. Which relocation or symbol spelling would you inspect first if the same literal linked on Darwin and failed on Linux?
4. How could an ELF header alone hide a broken hidden-depth argument?
