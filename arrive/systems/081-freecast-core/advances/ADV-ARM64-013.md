---
advance:
  id: "ADV-ARM64-013"
  title: "Ship the matched runtime in the offline macOS install"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "core", "packages", "hosts"]
  started_at: "2026-12-21T17:46:34.279009+00:00"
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

An installed kforth compiles projects offline using Apple tools, and the Mach-O program runs after copying it away from the checkout and compiler.

Depends on [ADV-ARM64-006](ADV-ARM64-006.md), [ADV-ARM64-012](ADV-ARM64-012.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Build the runtime for aarch64-apple-darwin at compiler packaging time and embed the matching archive. Record ABI, architecture, SDK, deployment minimum and license contents; integrate upgrade and offline kit paths.
- [ ] Exercise clean installation, upgrade, uninstallation and an interrupted or mismatched runtime link. Gate on Apple Silicon CI; check the oldest proposed macOS version on a real compatible host.

## Acceptance and evidence

Build math and the resource fixture from an installed kit without Cargo or rustc on PATH. Copy only the executable to a supported Mac and run it without kforth. Inspect file, otool headers/load commands/dependencies and codesign --verify. Report the oldest OS actually tested.

## Risk and rollback

Keep the prior working installation available until its replacement passes the smoke check. Publish only the supported OS floor demonstrated by evidence.

## Check for Understanding

1. Who builds the runtime archive, and when?
2. What reveals a runtime ABI mismatch?
3. Which load command records the deployment minimum?
4. Why does a successful build on the newest SDK leave the oldest-OS claim open?
