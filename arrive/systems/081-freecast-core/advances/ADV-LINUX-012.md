---
advance:
  id: "ADV-LINUX-012"
  title: "Install matched offline GNU/Linux kits"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "packages", "core", "hosts"]
  started_at: "2026-12-21T19:14:26.793904+00:00"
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

An installed compiler links commands on its matching architecture without Cargo or rustc and a copied program runs on the demonstrated Linux baseline.

Depends on [ADV-LINUX-011](ADV-LINUX-011.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Extend install.py, dist/package.py and the release workflow with one GNU kit per target. Include runtime identity, compiler digest, ABI and notices. Keep verification before replacement and recover managed upgrades across interruption. Document the required C tools/headers for building and actual dynamic libraries for execution.

## Acceptance and evidence

Run clean install, upgrade, rollback after failed verification and uninstall, retaining an unrelated file. Build math, buffer and a locked project offline with Rust tools unavailable and local C tools available. Run copied executables after uninstall in clean userspaces on both native architectures. Record ELF interpreter, NEEDED entries, GLIBC symbol versions and tested OS/CPU floors for CLI and products.

## Risk and rollback

Retain the previous verified kit and limit the compatibility statement to the tested Linux combinations.

## Check for Understanding

1. Which tools belong on the build host and which on the run host?
2. What could make an ELF fail to start despite the correct e_machine?
3. How would a mismatched archive affect a staged upgrade?
4. How would you demonstrate support for an older glibc userspace without claiming its host kernel was tested?
