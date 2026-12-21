---
advance:
  id: "ADV-CORE-021"
  title: "Scan byte classes under the buffer work meter"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "checker", "runtime", "backend", "hosts"]
  started_at: "2026-12-21T15:12:41.074811+00:00"
  implementation_completed_at: "2026-12-21T15:18:23.429660+00:00"
  review_time_estimate_minutes: 88
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 45
  risk_flags: []
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: "complete"
---

## Objective

Allow a parser to scan a bounded Buffer for a class of bytes within the existing instruction and buffer-work limits. The downstream consumer is the bowling scorer.

## Behavioral Change

`bspan ( &Buffer &Buffer i32 -- i32 )` consumes two shared loans and returns the stopping offset. Callers may define any byte class with a 256-byte table. Empty suffixes are valid. The first nonmember is inspected and charged. [Language contract](../../../../docs/tech-direction/storage.md#checked-ranges)

## Planned Implementation Tasks

- [x] Add a portable language witness with boundary and exact-work cases.
- [x] Check the loans and implement matching Rust and direct-Wasm behavior.
- [x] Install the compiler, replay the sibling project and record the lesson.

## Bug Fixes

The previous scorer consumed 57 checked instructions per trailing space. Its new whitespace scan pushes that work into the existing bounded buffer operations.

## Risk + Rollback

An off-by-one could consume the next token or give repeated first-byte mismatches free work. The exact-budget fixture distinguishes both. Revert the consumer before withdrawing the primitive. The spelling `bspan` is now reserved.

## Evidence

Implementation `2cabb4b`. The [fixture](../../../../tests/fixtures/byte-span.kf) first failed with “unknown word” and now passes 11 assertions on interpreter, native, WASI, Rust-backed Wasm and direct Wasm. Checked wrong loan modes, the Rust workspace, strict Clippy, the browser compiler build, and same-instance downstream replies. [Measured consumer results](../../../../docs/evaluations/direct-owned-exports.md#parser-repair) · [Lesson](../../../../docs/learning/byte-span.md).

## Check for Understanding

1. Starting at 1 in the fixture, predict the integer on the stack and how many bytes were inspected.
2. Trace a shared loan from the checker through `Store::byte_span` and the direct emitter. What happens to the two owners afterward?
3. Why does the `tight` case with one fewer available work unit trap? What would charging only skipped bytes miss?
4. How would a parser distinguish JSON whitespace from form feed while preserving the next unread token?
