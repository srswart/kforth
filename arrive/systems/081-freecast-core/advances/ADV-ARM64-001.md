---
advance:
  id: "ADV-ARM64-001"
  title: "Link the first checked integer word as an ARM64 command"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "backend", "core"]
  started_at: "2026-12-21T17:46:34.199795+00:00"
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

Build an integer literal returned by a private main into a thin ARM64 Mach-O. The executable prints its value and exits successfully after being copied away from the build tree.

Depends on [ADV-BACKEND-020](ADV-BACKEND-020.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The build driver accepts the opt-in command target on Apple Silicon. The emitter starts at the checked private main and follows linked calls. Apple clang assembles the numeric word symbols and links the C command shim under the build lock. A successful link publishes the executable by rename.

## Implementation tasks

- [x] Add the opt-in backend to build dispatch and per-command help. Reuse checked file, library, project and locked-bundle loading. Preserve linked IDs and reject unsupported reachable operations with their word and span before tool invocation.
- [x] Emit numeric assembly symbols and a leaf using the design’s four-argument private ABI. Supply a minimal command-entry shim. Use xcrun, an explicit SDK and deployment target, argument-vector invocation, the existing per-target lock and atomic publication.

## Acceptance and evidence

The initial publication test failed with `Invalid build target`. On macOS 27.3 with SDK 27.3, the completed test copied and ran the executable with an empty PATH. It printed exactly `49\n`, exited 0, passed signature verification, declared deployment minimum 13.0, and linked only libSystem. A rebuild with an invalid developer directory failed with empty stdout and preserved the previous bytes. A reachable String operation was rejected even with that same invalid directory. File, attached library, standard library, project and trusted-bundle routes ran.

Run `cargo build --locked && python3 tests/arm64_macos/integer.py -v` on Apple Silicon. [Executable acceptance tests](../../../../tests/arm64_macos/integer.py) · [Worked exercise](../../../../docs/learning/arm64-integer.md)

## Risk and rollback

Keep the route opt-in. Withdraw its CLI dispatch if a link failure publishes an old executable.

## Check for Understanding

1. When [the shim](../../../../src/backend/arm64_macos/command.c) calls the word that computes 49, predict the value through the result pointer and the value in w0.
2. Follow a locked bundle from the [project selection](../../../../src/driver/project.rs) to the [emitter](../../../../src/backend/arm64_macos/mod.rs). Where are stable call indices preserved?
3. After a successful build, break SDK discovery in the [publication test](../../../../tests/arm64_macos/integer.py). What should stdout, status and the previously published bytes show?
4. Add a word containing a String operation. How do the results differ when main calls it and when it is unreachable? Which diagnostic would prove the assembler ran too early?
