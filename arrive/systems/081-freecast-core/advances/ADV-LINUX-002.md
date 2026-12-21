---
advance:
  id: "ADV-LINUX-002"
  title: "Build a host-matched runtime and stage Linux ELF links"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "arm64", "runtime", "core"]
  started_at: "2026-12-21T19:14:26.728517+00:00"
  implementation_completed_at: "2026-12-21T19:37:40.385168+00:00"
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

Provide an internal Linux link path that takes checked assembly, the C entry and the bundled archive for one GNU target.

Depends on [ADV-LINUX-001](ADV-LINUX-001.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Extend build.rs to build and embed a versioned native runtime for each supported GNU triple. Retain the Darwin ABI marker for Mac clients. Select the target from the compiler build, invoke the native C driver as an argument vector, use private per-attempt staging, and publish atomically only on successful link. Record toolkit assumptions and diagnostic paths.

## Acceptance and evidence

Link a fixture from a directory containing spaces. Replace the runtime with the opposite-machine archive and with a same-machine archive lacking the expected ABI marker in the test harness. Require each failure to return a diagnostic, emit no path and preserve the prior executable.

## Risk and rollback

Keep the Linux linker internal until it rejects a wrong target archive and protects the previous artifact.

## Observed result

The Linux C driver links a host-matched, ABI-tagged archive in a private directory. A missing tool, a foreign ELF object and a same-machine archive with its ABI symbol changed all preserved the most recent executable on both targets. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [src/driver/build/linux_direct.rs](../../../../src/driver/build/linux_direct.rs) and the linked evidence.

1. Follow the link from checked assembly to the name printed by the CLI. At which operation does the new file become visible?
2. Predict the result of building 99 after a working build of 11 when the archive advertises an old ABI.
3. Why must a foreign object be pulled from the archive for the wrong-machine control to mean anything?
4. Which tool and runtime identities would you record when adding a third GNU target?
