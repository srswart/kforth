---
advance:
  id: "ADV-BACKEND-027"
  title: "Schedule scalar loop transfers without stack staging"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "arm64", "linux"]
  started_at: "2026-12-22T09:18:05.417806+00:00"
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
  mode: implementation
  facets: ["software"]
  work_products: ["production_code"]
  status: planned
---

## Objective

Eligible register-only loop edges preserve simultaneous assignment without writing temporary stack slots.

Depends on [ADV-ARM64-017](ADV-ARM64-017.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Planned outcome

In frame.rs schedule moves using physical locations. Drop identities, resolve acyclic transfers in dependency order, and break cycles with an available scratch register of the right width. Respect reserved ABI registers and retain the existing staging path for mixed resources, spills or unavailable scratch.

## Acceptance and evidence

Add identity, repeated source, swap and three-cycle fixtures with distinguishable inputs. Include a pressured mixed edge and a nested loop. Check the GCD hot back edge in the emitted instructions, compare frozen checksums and run the independent register caller on all three native targets.

## Risk and rollback

Choosing a scratch register that is still live corrupts the caller or a later copy. Select the old staged transfer for any unsupported edge.

## Check for Understanding

1. Predict the two destinations when 3 and 7 exchange places. What does sequential assignment do?
2. Trace a three-cycle in frame.rs. Where is the first displaced value kept?
3. How can two checked IDs occupy one physical location at an edge?
4. Which control detects scratch corruption even if the final GCD sum is right?
