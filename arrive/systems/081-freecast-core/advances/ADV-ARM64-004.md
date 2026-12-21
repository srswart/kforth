---
advance:
  id: "ADV-ARM64-004"
  title: "Move and borrow resources through the native runtime ABI"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "runtime", "checker", "backend"]
  started_at: "2026-12-21T17:46:34.220711+00:00"
  implementation_completed_at: "2026-12-21T18:22:44.572850+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tdd:red-green", "tests:integration", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Cells, owned buffers and UTF-8 strings cross generated calls with checked ownership, work accounting and exactly one cleanup on success or failure.

Depends on [ADV-ARM64-003](ADV-ARM64-003.md), [ADV-CORE-021](ADV-CORE-021.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The development compiler embeds the matching static archive. Generated words move 32-bit handles, pass loans to shared storage operations and release dropped owners. A committing call snapshots state and validates retained buffers. A failed call discards its output and draft state.

## Planned implementation tasks

- [x] Add the versioned runtime archive and context-owned handle table; package an initial matching archive with the development compiler. Keep native pointers in pointer-width fields. Expose checked operations for allocation, moves, explicit clone, reads, writes, strings and bspan.
- [x] Track cleanup obligations across branches and error exits. Stage state and output until commit. Preserve source diagnostics from the shared checker for conflicting or escaping loans.

## Acceptance and evidence

The first ARM builds stopped at Text, Borrow or Buffer. The completed differential commands returned 10 for borrowed strings, 42 for buffer writes and cloning, 10 for cells, 404 for the retained update and 2 for the scan. A copied compiler with an empty PATH and missing Cargo and Rust built and ran the borrowed fixture. Two invalid-loan sources produced byte-identical frontend diagnostics on native and ARM64 with SDK discovery disabled. The runtime counter observed one release after a slot transfer on each of explicit drop and injected read failure. A retained-limit failure restored the original cells and buffer slots.

[Runnable exercise and answers](../../../../docs/learning/arm64-resources.md) · [Qualification and reproduction commands](../../../../docs/evaluations/arm64-resources.md)

## Risk and rollback

Keep unsupported resource operations diagnosed until cleanup, rollback and byte bounds pass. Revert runtime and caller ABI together.

## Check for Understanding

1. Trace `1 buffer clone mark drop read-first` in [the exercise](../../../../docs/learning/arm64-resources.md). Which value slot owns each allocation after the call?
2. Why does [the command shim](../../../../src/backend/arm64_macos/command.c) take a snapshot even when main is the only entry? Predict the effect on the work charge for a first mutation of a named buffer.
3. In [the byte-span fixture](../../../../tests/fixtures/byte-span.kf), which byte consumes the third work unit in the last successful scan? How much work does starting at EOF consume?
4. In the [release-counter test](../../../../crates/kforth-arm64-runtime/src/lib.rs), follow the buffer through its slot and a failing read. Which boundary releases the owner and which restores the slot?
5. Move the shared loan to the return stack before calling `mark`. Which source locations does the checker identify?
