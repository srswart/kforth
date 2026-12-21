---
advance:
  id: "ADV-WIT-002"
  title: "Export owned bytes and UTF-8 text through canonical adapters"
  system: "081-freecast-core"
  primary_component: "wit"
  components: ["wit", "checker", "backend", "runtime", "core", "hosts"]
  started_at: "2026-12-21T12:18:13.846449+00:00"
  implementation_completed_at: "2026-12-21T12:27:04Z"
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Make a Buffer-to-Buffer application word callable by a generic host byte pump. [Design and worked baseline](../../../../docs/tech-direction/wasm-components.md)

Depends on [ADV-WIT-001](ADV-WIT-001.md).

## Behavioral Change

Run the body tests in the interpreter. Wrap a one-function reverse-bytes world with wasm-tools and assert C3 A9 becomes A9 C3 from the component host. Wrap echo-text separately and assert é round-trips. Exercise empty and repeated calls, failure cleanup, loan rejection and both legacy scalar interfaces.

## Planned Implementation Tasks

- [x] Confirm the advance branch and inspect affected CFUNotes.
- [x] Add owned export types to signature checking and explicit backend capability diagnostics. Emit conditional allocation, input validation, bounds accounting, result storage and post-return on Rust-backed Wasm.
- [x] Give the initialized project offline access to the language, standard library and specification references, and test its installed Stage 1 example outside the checkout.
- [x] Start with the failing acceptance fixture. On shipment update the installed LLM guide, learning trace, separate exercise answer and versioned practice checks. Test both a correct example and the plausible error below.

## Risk + Rollback

Keep the legacy scalar adapter selectable. Withdraw owned signatures for a backend that cannot preserve the approved allocation lifetime.

## Evidence

- [x] Record commands, fixture inputs, expected and observed outputs for the acceptance cases above.

## Bug Fixes

None recorded at planning time.

## Changes Made

2026-12-21 · The interpreter fixture failed first on the old export checker in commit 48b6485. The [host replay](../../../../tests/components/owned.py) now checks the two component worlds, exercises repeated and failed core calls, and verifies transaction rollback. The project test verifies the three installed references. A separate replay of the installed guide in a fresh project returned "é". The [lesson](../../../../docs/learning/wasm-exports.md) traces both boundary calls. Validation used the full Rust workspace suite, strict Clippy, the Wasm compiler check, and local Wasmtime and Node. The three body assertions passed on the interpreter and all four compiled test targets. One [tried CFUNote](../../../evidence/ADV-WIT-002.json) records a negative fixture that failed too early.

## Check for Understanding

1. What result does the [byte fixture](../../../../tests/components/owned.kf) produce for a buffer containing decimal 195 and 169?
2. Follow an input owner through the [adapter generator](../../../../src/component/mod.rs) and the [exchange runtime](../../../../src/component/exchange.rs). When can its input allocation be released?
3. The raw host reads a result and immediately tries a scalar export. What must it do first?
4. The prefix call increments a cell and then splits é. What does the next scalar read return?
5. How would you expose arbitrary binary output through WIT when it contains an invalid UTF-8 sequence?
