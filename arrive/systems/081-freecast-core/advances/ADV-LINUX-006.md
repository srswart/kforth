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
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [quality]
  work_products: [test_automation]
  status: planned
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

## Check for Understanding

1. How could a Rust-backed artifact pass a machine-header check?
2. Which two streams distinguish the output fixture from a command returning 7 silently?
3. What does running a copied binary check beyond a successful link?
4. Which observation tells a checker rejection apart from a trap in generated code?
