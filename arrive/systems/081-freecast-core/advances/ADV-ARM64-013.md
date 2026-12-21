---
advance:
  id: "ADV-ARM64-013"
  title: "Ship the matched runtime in the offline macOS install"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "core", "packages", "hosts"]
  started_at: "2026-12-21T17:46:34.279009+00:00"
  implementation_completed_at: "2026-12-21T19:00:58.643581+00:00"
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

An installed kforth compiles projects offline using Apple tools, and the Mach-O program runs after copying it away from the checkout and compiler.

Depends on [ADV-ARM64-006](ADV-ARM64-006.md), [ADV-ARM64-012](ADV-ARM64-012.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Implementation and remaining qualification

- [x] Package the release runtime in the compiler and identify its ABI, target, SDK, deployment setting, length, digest and notices in the kit.
- [x] Exercise offline installation, failed and successful upgrades, removal and standalone commands on macOS 27.3. Configure Apple Silicon CI to repeat the gates.
- [ ] Follow-up agreed with the requester. Run the kit on an Apple Silicon Mac running macOS 13 before extending the qualified OS range.

## Acceptance and evidence

The installed kit built math, an owned buffer and a locked project with an empty PATH. After uninstall and removal of the build tree their copies returned 49, 42 and 20. The linker recorded macOS 13.0 and SDK 27.3. Each executable passed strict signature verification and depended only on libSystem. The sole observed OS is macOS 27.3. A mismatched manifest and a failed SDK smoke check preserved the previous receipt and executable. [Measured identities](../../../evidence/arm64-delivery/install.json) · [Kit exercise](../../../../docs/learning/arm64-delivery.md)

## Risk and rollback

Keep the prior working installation available until its replacement passes the smoke check. Publish only the supported OS floor demonstrated by evidence.

## Check for Understanding

1. Trace the stack after the store, read and `nip` in the [installer smoke program](../../../../install.py). Why would verifying the version and REPL alone miss a link failure?
2. Follow the archive from [the compiler build](../../../../build.rs) to the installed command. Which machine needs Cargo? Which invocation needs an Apple SDK?
3. Suppose installation stops between replacing the executable and finalizing its receipt. Which two identities can recovery accept, and what should happen to an unrelated file?
4. Your Mach-O contains `minos 13.0`. Which steps in [the kit test](../../../../tests/arm64_macos/delivery.py) would you repeat on macOS 13 before adding it to the qualified range?
