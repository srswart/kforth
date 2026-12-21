---
advance:
  id: "ADV-LINUX-013"
  title: "Evaluate Linux artifact publication and runtime safety"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "runtime", "core", "hosts"]
  started_at: "2026-12-21T19:14:26.800414+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [security]
  work_products: [test_automation]
  status: planned
---

## Objective

Demonstrate that failed or overlapping Linux builds preserve a complete installed command and bound resource cleanup on each architecture.

Depends on [ADV-LINUX-012](ADV-LINUX-012.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Evaluation procedure

Review the trusted tool and output directories, argument-vector invocation, runtime matching, executable stack flags, PIE, dynamic dependencies and runtime bounds. Reuse the controlled public-driver and test-only failure paths in disposable build trees. Classify findings, fixes, severity and remaining risk per architecture.

## Acceptance and evidence

Test missing tools, wrong ELF machine, incompatible ABI, an interrupted link with a surviving child, and concurrent callers. Retain exit, streams, previous/new identity and the result of running each captured artifact. Verify Linux GNU_STACK is non-executable, no build-tree RPATH/RUNPATH appears and failed ownership transactions restore state. Retest resolved blockers.

## Risk and rollback

Hold the affected artifact on an unresolved publication, dependency or ownership finding.

## Check for Understanding

1. Who is allowed to rename a staged ELF into place?
2. Why can a linker continue after its parent dies?
3. Which observations distinguish an old working program from a successful rebuild?
4. Where would you look for a private build path in the dynamic metadata?
