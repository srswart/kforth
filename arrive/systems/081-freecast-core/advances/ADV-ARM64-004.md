---
advance:
  id: "ADV-ARM64-004"
  title: "Move and borrow resources through the native runtime ABI"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "runtime", "checker", "backend"]
  started_at: "2026-12-21T17:46:34.220711+00:00"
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

Cells, owned buffers and UTF-8 strings cross generated calls with checked ownership, work accounting and exactly one cleanup on success or failure.

Depends on [ADV-ARM64-003](ADV-ARM64-003.md), [ADV-CORE-021](ADV-CORE-021.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Add the versioned runtime archive and context-owned handle table; package an initial matching archive with the development compiler. Keep native pointers in pointer-width fields. Expose checked operations for allocation, moves, explicit clone, reads, writes, strings and bspan.
- [ ] Track cleanup obligations across branches and error exits. Stage state and output until commit. Preserve source diagnostics from the shared checker for conflicting or escaping loans.

## Acceptance and evidence

Run the borrowed String fixture (10), byte-span assertions, retained-buffer updates and invalid-loan fixtures. Add a runtime test counter for a moved owner on both success and injected failure. Require one release; show that an independent clone can change without altering the source. A bspan nonmember consumes one work byte.

## Risk and rollback

Keep unsupported resource operations diagnosed until cleanup, rollback and byte bounds pass. Revert runtime and caller ABI together.

## Check for Understanding

1. Which side owns a handle after a move?
2. What work does bspan charge at the first nonmember versus EOF?
3. How does a loan saved on the return stack affect &mut?
4. Which observation distinguishes a clone from a second handle to the same mutable bytes?
