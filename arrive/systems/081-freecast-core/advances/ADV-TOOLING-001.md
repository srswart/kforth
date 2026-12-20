---
advance:
  id: "ADV-TOOLING-001"
  title: "Map checked workspace revisions back to source files"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "packages", "syntax", "checker", "core"]
  started_at: "2026-12-19T13:11:00Z"
  implementation_completed_at: 2026-12-20T15:34:53Z
  review_time_estimate_minutes: 122
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 70
  risk_flags: [public_api, caching, concurrency]
  evidence: ["tidy:preparatory", "tdd:red-green", "tests:unit", "tests:integration", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#editor-workspace-revisions) · Follows [ADV-WEB-019](ADV-WEB-019.md)

Give editor services one consistent view of unsaved sources, locked libraries, generated words and related diagnostic locations.

## Behavioral Change

An edit can trigger checking without saving or executing code. A diagnostic points to the correct revision, file and token.

Recheck complete callers from an immutable set of buffers. Keep paths separate from declared module names. Compare a UTF-16 range with the CLI column after replacing é with 🦀 and compare an empty current report with an obsolete one.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Extend the mapping used by `src/libraries.rs` and `src/lib.rs` to retain file identities, primary and related spans, expansion origins and negotiated editor positions.
- [x] Build immutable workspace revisions under `src/tooling/`. Overlay open buffers, invalidate affected dependents and drop obsolete results. Compare with a fresh full check.

## Bug Fixes

The first lock mismatch selected an empty span at byte zero. The editor now locates the first changed character, including a full CRLF pair, or the end of a truncated file. The loan fixture has a stable LF baseline so the lesson can construct the CRLF edit once on every checkout.

## Risk + Rollback

A stale location can point at another owner or clear a newer diagnostic. Every accepted file change invalidates all callers that list that file. Only a report for the current snapshot is publishable. To isolate a cache defect, check each complete root afresh. To withdraw this API, remove the tooling export, module, example and dedicated tests together. No CLI, lock, protocol or browser format changed.

## Evidence

- [x] Map both sites of `tests/fixtures/loan-error.kf` through edits involving an emoji and CRLF. Round-trip byte spans and UTF-16 positions in root and library files.
- [x] [Integration tests](../../../../tests/tooling.rs) map the first `&` and final `drop` through reordered libraries sharing a basename with the caller. They map a staged `/` and the generated name to separate files. The three negotiated encodings give starting characters 18, 16 and 15 for the same loan.
- [x] Two edits to a shared dependency finish in reverse order. Only the newest report reaches both callers. Close restores the disk copy. The [cache test](../../../../src/tooling/mod.rs) compares four transitive edits with fresh checks while an unrelated root reuses its result. A failing runtime division in `main` stays unevaluated.
- [x] The first `cargo test --locked --test tooling` failed to import `kforth::tooling`. The initial pin test then selected empty text instead of `+`. All nine integration tests and two tooling unit tests passed after implementation. The preparatory extraction passed all 284 prior Rust tests.
- [x] Ran the [example](../../../../examples/workspace.rs) and checked T56 through W56 from [Lesson 98](../../../../docs/learning/phase-20.md). The repair passed. Omitting the last drop left one value. The REPL returned 4 bytes for 🦀 and 2 for é.

## CI Evidence Notes

Local checks on the implementation through `f951fb6` passed. Ran `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (295 tests), `cargo build --release --locked`, `cargo run --release --locked --example workspace`, `cargo build --release --locked --example kforth_web --target wasm32-unknown-unknown` and `cargo check --locked --lib --target wasm32-wasip1`. Also passed `node tests/perf/perf.test.mjs` (7) and `python3 tests/installer.py -v` (4). [Hosted runs](https://github.com/srswart/freecast/actions/workflows/kforth.yml) follow a push.

## Changes Made

The aggregate review score exceeds 60. Review the following commits separately. Keeping a single advance lets the same fixture exercise mapping, publication and the teaching example together.

1. `2e8be8d` and `0f42515` open the advance and isolate file lookup. `1eeb7e7` specifies the editor contract before implementation.
2. `019e93c` converts positions. `73f3fbd` checks complete callers and maps locations. `b49bb76` checks reuse and stale reports.
3. `4954bfa` and `e216ccf` demonstrate an unsaved repair with stable input bytes. `7770e18` and `f951fb6` test and implement exact lock mismatch locations.
4. `6a2f0dd` adds the lesson and exercises. [CFUNotes](../../../evidence/ADV-TOOLING-001.json) record the experiments. The protocol belongs to [ADV-TOOLING-002](ADV-TOOLING-002.md).

## Check for Understanding

1. In [the loan fixture](../../../../tests/fixtures/loan-error.kf), what remains after the first `drop`? Why does replacing the second `&` with `&mut` move the failure?
2. Suppose the caller, the first attachment and the second attachment all have the same basename. How does [the assembler](../../../../src/libraries.rs) recover the second attachment’s identity when it appears first in the combined source?
3. Run [the example](../../../../examples/workspace.rs). Why does the first loan move three bytes but only one UTF-16 unit across the edit? What should [the mapper](../../../../src/tooling/position.rs) return inside a surrogate pair or a CRLF?
4. In [the generated-word test](../../../../tests/tooling.rs), which source owns the failing division and which owns `answer`? What would go wrong if both offsets used the caller’s start?
5. In [the transitive dependency test](../../../../src/tooling/mod.rs), versions 2 and 3 have identical text. Which field still has to change? How would you prove an unrelated caller can reuse its result?
6. Why does [accept](../../../../src/tooling/mod.rs) compare snapshot identities? Construct two workspaces with matching revision numbers. Explain how discarding a stale report differs from publishing a current empty one.
