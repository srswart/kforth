---
advance:
  id: "ADV-WIT-003"
  title: "Call a declared integer host function"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "syntax", "checker", "backend", "runtime", "hosts"]
  started_at: "2026-12-21T12:18:13.853082+00:00"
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

Resolve an explicitly named module/function pair through a checked word with an integer effect. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-002](ADV-WIT-002.md).

## Behavioral Change

Instantiate a module in Node with host.add, call it with 7 and −2, and assert 5 plus one call with the ordered pair. Compare the interpreter trace. Reject a missing import, invalid declared effect and duplicate identity. Confirm import-free programs retain their original shape.

## Planned Implementation Tasks

- [ ] Confirm the advance branch and inspect affected CFUNotes.
- [ ] Settle declaration spelling, scope, duplicate names and target diagnostics. Carry import identity and effect through checked IR.
- [ ] Emit core Wasm imports on the Rust-backed path and provide a test-only interpreter host. Classify host calls as effectful in staged expressions, contracts and speculative execution.
- [ ] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Disable user-declared imports independently of reviewed built-in bindings.

## Evidence

- [ ] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

Planned. Acceptance evidence is pending.

## Check for Understanding

1. Which two integers does the host see for 7 −2 add?
2. Where is an import distinguished from a kforth module use?
3. Which check stops a contract from invoking an effectful host?
4. How would a subtraction fixture expose swapped arguments hidden by addition?
