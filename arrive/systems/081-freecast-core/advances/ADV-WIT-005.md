---
advance:
  id: "ADV-WIT-005"
  title: "Build a validated component from a selected WIT world"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "core", "backend", "hosts"]
  started_at: "2026-12-21T12:18:13.866354+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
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

Produce the component artifact in one explicit build from local WIT inputs. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-004](ADV-WIT-004.md).

## Behavioral Change

Build the scalar, byte export and import fixtures from a fresh project with one kforth command each. Run wasm-tools validate and component wit, compare expected names/types and invoke an export. A mismatched world or failed tool exits without publishing a misleading component. Repeat legacy core-module and Preview 1 builds.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Add a component target and world selector. Resolve versioned interface names and dependencies locally and compare WIT and checked effects before publishing.
- [ ] Drive compatible wasm-tools embed and component new from the CLI. Include world and dependency contents in freshness checks, diagnose missing tooling, and preserve atomic build output.
- [ ] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

The standalone core module and explicit wrapping steps remain usable if integrated packaging is withdrawn.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. What distinguishes the selected WIT world from a core export name?
2. Where must a changed WIT dependency invalidate the artifact?
3. How would you diagnose a valid Wasm module with the wrong export version?
4. Which independent host call proves the output can be instantiated?
