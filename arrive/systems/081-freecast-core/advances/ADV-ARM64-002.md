---
advance:
  id: "ADV-ARM64-002"
  title: "Preserve word frames, branches and staged calls"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "checker", "backend"]
  started_at: "2026-12-21T17:46:34.207307+00:00"
  implementation_completed_at: "2026-12-21T18:07:41.702272+00:00"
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

Nested calls, loops, depth queries and generated integer words carry the same values across calls and joins as Rust-backed native.

Depends on [ADV-ARM64-001](ADV-ARM64-001.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The emitter stores checked values in a per-word frame. Calls pass the data-stack prefix separately from the new word’s arguments. Both logical stacks use value IDs across joins. Parallel transfers stage all sources before writing the destinations.

## Implementation tasks

- [x] Lay out aligned spill slots, outgoing arguments and the saved frame/link registers. Implement hidden caller depth, return-stack values and parallel copies at joins. Keep x18 reserved.
- [x] Reuse frontend specialization for define:/make, bracket evaluation and spliced quotation helpers. Resolve ordinary calls using the linked dictionary, including forward-linked generated words.

## Acceptance and evidence

At the leaf-only revision, the differential tests rejected ordinary calls. Both targets now return 49 for math, 4 for the branch fixture, 12 for depth, 43 for the staged adder and 42 for the spliced quotation. The wide call sums 32 arguments and retains 90 below the call, returning 586. Swapping the pair twice returns −4. A separate 50,000-operation branch crosses both short branch and small frame-offset encodings and returns 50000.

Run `cargo build --locked && python3 tests/arm64_macos/integer.py -v` on Apple Silicon. [Executable acceptance tests](../../../../tests/arm64_macos/integer.py) · [Worked exercise](../../../../docs/learning/arm64-integer.md)

## Risk and rollback

Keep the leaf fixture running while disabling any affected branch or call lowering until the join tests pass.

## Check for Understanding

1. Trace the hidden depth at the call to `measure-depth` in [direct-depth.kf](../../../../tests/fixtures/direct-depth.kf). Which frame contains the caller’s prefix and which argument carries its height?
2. Trace `3 7 2 flip-n` through both iterations of [direct-loops.kf](../../../../tests/fixtures/direct-loops.kf). Which value would a sequential copy lose on the first iteration?
3. Walk the [emitter](../../../../src/backend/arm64_macos/mod.rs) from `main` in the quotation fixture to its private helper. Why would renumbering only the emitted words change the call?
4. In [the wide-call test](../../../../tests/arm64_macos/integer.py), where does the 90 survive? Which instruction encoding must change when the byte distance to an IF arm grows past the short conditional branch range?
