---
advance:
  id: "ADV-SYNTAX-011"
  title: "Read quoted fixtures as exact UTF-8 bytes"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "runtime", "backend", "stdlib", "hosts"]
  started_at: "2026-12-21T13:13:51.932224+00:00"
  implementation_completed_at: 2026-12-21T13:17:33.163452+00:00
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: []
  evidence: ["tests:unit", "tests:integration", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Let a developer read an exact HTTP request and reply directly in a kforth assertion. [Executed application fixture](../../../../docs/learning/cockpit-answers.md#compare-with-the-application)

## Behavioral Change

Raw literals admit quoted keys without changing ordinary string syntax. UTF-8 reads operate on borrowed Strings, and conversion produces an independent Buffer. Cursor and read-result records let a caller recover the offset, owner and next byte.

## Changes Made

The shared scanner handles raw text and goal intent. The interpreter, generated Rust and direct emitter implement the byte operations. Bytes supplies portable conversion, comparison and cursor words. The consumer fixture exercises all five runners.

## Evidence

[Walkthrough](../../../../docs/learning/cockpit.md) · [Answers, commands and observed results](../../../../docs/learning/cockpit-answers.md)

## Risk + Rollback

Two new primitive spellings become reserved. Existing strings retain their original contents. Cursor records are an opt-in library experiment. The consumer keeps its existing generator.

The combined branch scored 120 against `5fc0e31`. Review the language and portable library in `672f775` first. In `3f9b69f`, review the verification and publication paths in `src/repl/cockpit.rs` alongside the headless tests, then the keyboard frontend alongside the pseudo-terminal walkthrough. The CLI skipped immutable attestation because this checkout has no ARRIVE lock.

## Check for Understanding

1. At the end of `Bytes::from-text`, which two values are on the stack immediately before `nip`?
2. Follow the closing delimiter through `src/syntax/mod.rs`. Why is a backslash before an interior quote still a byte?
3. Compare UTF-8 byte 1 and a one-byte String prefix of é. Which instruction can trap?
4. Trace two successful cursor reads and the EOF read. Where is the input owner on each return?
5. Change the expected roll index from 1 to 0 in the reply. How does the first byte offset localize the failure?
