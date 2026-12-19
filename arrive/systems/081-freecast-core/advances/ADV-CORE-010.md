---
advance:
  id: "ADV-CORE-010"
  title: "Load reusable libraries consistently across hosts"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "checker", "repl", "web", "hosts"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: 2026-12-19T01:55:03.196569144Z
  review_time_estimate_minutes: 189
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 104
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 12](../../../../docs/roadmap.md#phase-12) · [Current name rules](../../../../docs/tech-direction/prototype-contract.md#phase-6a-names-and-comments) · Follows [ADV-SYNTAX-007](ADV-SYNTAX-007.md)

Reuse a checked library across programs without copying its source into every caller.

## Behavioral Change

The same set of explicitly supplied module sources works in a terminal and a browser. A failed import leaves the previous interactive dictionary usable.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CORE-010.
- [x] Define how the CLI and browser supply a closed set of sources. Report missing modules, duplicate identities and cycles with an import path.
- [x] Load dependencies in a deterministic order and publish the dictionary only after the entire import succeeds. Preserve the standard library and existing single-file path.
- [x] Provide two callers of one shared module and teach how to diagnose a broken dependency.

## Bug Fixes

Calls and SEE could disagree on imported words containing a dot. Both now try the complete spelling before resolving a record projection.

## Risk + Rollback

A partial import may expose new words after a failure. Discard the candidate module set and retain the last successful session.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Compare both callers on all five paths. Verify that two modules importing the same dependency resolve one definition.
- [x] Try a missing source and a dependency cycle. Check the reported path, then run a saved token from the previous dictionary.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` the CLI and assembly probes in 34778f4 failed before 9b74347 implemented the loader. Review the [loader](../../../../src/libraries.rs), [tests](../../../../tests/libraries.rs), host integration, playground and teaching updates as separate commits. Corrected the test harness to handle temporary paths during checksum checks.
- In d14ea98 the new browser cycle scenario returned 0 on the old engine. After d973256 the same probe reported the import path and the saved token still produced 42. Verified local file selection, download and a second caller offline at phone widths in Chromium. The terminal and browser use the same loader.
- The punctuation regression failed in 9218c3c and passed after c5a6dfc. The [shared examples](../../../../examples/library) return 20 and 4 across native, WASI, compiled browser Wasm and both REPLs. At −3 the exported words return −15 and −3. Both compiled Wasm artifacts have no imports.
- Local checks passed 187 tests in each of debug and release, Clippy with warnings denied, formatting, 123 host checks and 86 browser checks. The interactive engine measures 605,591 bytes. A separate check downloaded base.kf and compared the original bytes at 320, 390 and 1280 pixels.
- Verified all [four lessons](../../../../docs/learning/phase-12.md), the eight exercises with counterexamples and 618 documentation links. The [four notes](../../../evidence/ADV-CORE-010.json) cover the experiments behind questions 1, 2, 4 and 5.

## Check for Understanding

1. Trace 4 through both library callers. Why does the private factor helper in `examples/library/double.kf` construct `Base::Factor` explicitly?
2. What can go wrong if the loader joins two valid files with no separator? Predict the result when a final backslash comment precedes `use: Double` in the next file.
3. At the second visit to Base, which set in `src/libraries.rs` contains it? How does that differ from revisiting A in `A -> B -> A`?
4. How could a browser silently ignore the library list while passing every single-file test? Explain why the saved token and `[ 42 ]` after the cycle matter.
5. Why should `see x.y` and an ordinary call agree even after importing a record called X? Design a second probe for an actual field name.
