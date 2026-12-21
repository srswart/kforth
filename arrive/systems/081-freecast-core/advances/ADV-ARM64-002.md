---
advance:
  id: "ADV-ARM64-002"
  title: "Preserve word frames, branches and staged calls"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "checker", "backend"]
  started_at: "2026-12-21T17:46:34.207307+00:00"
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

Nested calls, loops, depth queries and generated integer words carry the same values across calls and joins as Rust-backed native.

Depends on [ADV-ARM64-001](ADV-ARM64-001.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Lay out aligned spill slots, outgoing arguments and the saved frame/link registers. Implement hidden caller depth, return-stack values and parallel copies at joins. Keep x18 reserved.
- [ ] Reuse frontend specialization for define:/make, bracket evaluation and spliced quotation helpers. Resolve ordinary calls using the linked dictionary, including forward-linked generated words.

## Acceptance and evidence

Compare examples/math.kf (49), tests/fixtures/direct-branches.kf (4), direct-depth.kf (12), staged.kf (43) and quotation.kf (42) with native. Add a many-live-value call and a swap on a loop back-edge; a sequential move that overwrites a source must change the expected pair.

## Risk and rollback

Keep the leaf fixture running while disabling any affected branch or call lowering until the join tests pass.

## Check for Understanding

1. Where does depth get the caller’s stack prefix?
2. Predict the two values after a swap on a back-edge.
3. Why does a spliced quotation need its private callee emitted?
4. Which value must survive the nested call when register pressure forces a spill?
