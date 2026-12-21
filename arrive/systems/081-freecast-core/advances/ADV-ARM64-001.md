---
advance:
  id: "ADV-ARM64-001"
  title: "Link the first checked integer word as an ARM64 command"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "backend", "core"]
  started_at: "2026-12-21T17:46:34.199795+00:00"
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

Build an integer literal returned by a private main into a thin ARM64 Mach-O. The executable prints its value and exits successfully after being copied away from the build tree.

Depends on [ADV-BACKEND-020](ADV-BACKEND-020.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Add the opt-in backend to build dispatch and per-command help. Reuse checked file, library, project and locked-bundle loading. Preserve linked IDs and reject unsupported reachable operations with their word and span before tool invocation.
- [ ] Emit numeric assembly symbols and a leaf using the design’s four-argument private ABI. Supply a minimal command-entry shim. Use xcrun, an explicit SDK and deployment target, argument-vector invocation, the existing per-target lock and atomic publication.

## Acceptance and evidence

Build a temporary file containing `: main ( -- i32 ) 49 ;`. Check stdout is exactly 49 plus a newline, exit is zero and stderr is empty. Inspect file type, architecture, dynamic dependencies and signature. Move the binary and run it without kforth on PATH. Repeat with a missing SDK and an unsupported word; require failure and no stale-success path.

## Risk and rollback

Keep the route opt-in. Withdraw its CLI dispatch if a link failure publishes an old executable.

## Check for Understanding

1. Where is the literal stored on successful return and what goes into w0?
2. Which component chooses the private entry word?
3. How would a missing SDK after a successful build expose stale publication?
4. Why use a generated numeric symbol for a word containing punctuation?
