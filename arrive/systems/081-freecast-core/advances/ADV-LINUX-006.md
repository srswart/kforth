---
advance:
  id: "ADV-LINUX-006"
  title: "Qualify the public integer build and failure paths"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "hosts", "core"]
  started_at: "2026-12-21T19:14:26.754638+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [quality]
  work_products: [test_automation]
  status: in_progress
---

## Objective

Qualify both Linux public drivers against the same integer and output contract, and preserve the passing Mac route.

Depends on [ADV-LINUX-004](ADV-LINUX-004.md), [ADV-LINUX-005](ADV-LINUX-005.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Evaluation procedure

Expand the checked-in commands.py smoke into a host matrix, exercising attached libraries, standard library, projects and locked bundles. Add malformed source and unsupported reachable vocabulary, wrong architecture, absent tools, language traps, stack pressure and both command streams. Run a changed-output control and verify that the harness fails.

## Acceptance and evidence

For each native Linux host retain the ELF header, exit and both streams for the same fixtures on both direct and Rust-native. Verify math 49, staged 43, quotation 42, output A followed by newline with result: 7 on stderr, and an empty stdout on the zero-divisor failure. A failed rebuild must leave its previous artifact executable and report no success path.

## Risk and rollback

Withhold integer qualification for the failing architecture and keep its public flag experimental.

## Observed result

Exact stdout, stderr, exit status and ELF machine were checked against the independent public cases on ARM64 and emulated x86-64. The integer groups exercised projects, locked bundles, libraries and failure paths. Native x86-64 rerun is outstanding. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [tests/linux_direct/commands.py](../../../../tests/linux_direct/commands.py) and the linked evidence.

1. Predict both streams and exit status of output.kf. Which comparison would catch an answer sent to the wrong stream?
2. Trace the copied executable from the path printed by build through its ELF machine check.
3. How can a successful process exit still fail the math oracle?
4. Which evidence distinguishes a source rejection from the divide-zero runtime failure?
