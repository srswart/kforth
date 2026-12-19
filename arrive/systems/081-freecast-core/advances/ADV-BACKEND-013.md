---
advance:
  id: "ADV-BACKEND-013"
  title: "Represent records and ownership-aware specializations"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-19T16:59:02Z
  review_time_estimate_minutes: 95
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 51
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:integration, tests:e2e, docs:updated]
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-11-records-and-generic-words) · Follows [ADV-BACKEND-012](ADV-BACKEND-012.md)

Lower nested record construction, field selection, loans and concrete generic bodies using checked type identities.

## Behavioral Change

Library calls can pass a record through a generic helper and recover owned text with the same rules as compiled Rust.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Derive private field layouts from checked declarations. Exercise scalar and owning records with `examples/records.kf` and `examples/generics.kf`.
- [x] Implement construction, projection, moves, release and specialization reuse. Include the shared `Base::Factor` from `examples/library`.

## Bug Fixes

The direct compiler previously rejected all records. The source checker and the default Rust target retain their existing behavior.

## Risk + Rollback

A name-based cache may mix distinct module types. Key by resolved identity and suspend affected layouts on a collision.

## Evidence

- [x] Compare `pack(3,7) = 37`, `score(3,7) = 40` and `measure(37) = 42`. Verify library exports `combined(4) = 20` and `difference(4) = 4`.
- [x] Reject a duplicated owning label and a mismatched module type. Confirm a copyable point may still be duplicated.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local verification through `cc66917` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (212 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (2 checks). Both `python3 tests/hosts.py` (227 checks) and `python3 tests/browser.py` (103 checks) passed twice in Chromium 156, including after the stronger fixtures in `f40136f`. All 38 prior direct programs retained identical binaries. See the [CI workflow](../../../../.github/workflows/kforth.yml). There is no remote run for these local commits.

Node 24 ran 7,172 checks per Wasm target over two fresh instances of each of six programs. The [examples](../../../../examples/records.kf) produced `pack(3,7) = 37`, `score(3,7) = 40` and [`measure(37) = 42`](../../../../examples/generics.kf). Both [library clients](../../../../examples/library) used the same `Base::Factor` definition and gave 20 for `combined(4)` and 4 for `difference(4)`. The [imported parcel](../../../../tests/fixtures/direct-fields.kf) returned 10 for projection and 54 for unpacking. The direct instance stayed at one memory page across 100,000 iterations of nested field discard.

Two extra probes exercised the limits. A 63-integer record passed through a generic helper and a two-record call on both routes. A 64th field exceeded the layout limit including the record itself. A separate nested string and pair program wrote a cell and emitted A before a possible division trap. Both Wasm routes returned 112, trap, 208, 287, trap and 432. Only the successful calls published output.

## Changes Made

- `1829a51` separated global and memory emission, extracted checked value transfers and shared the Wasm call graph reader. All 211 previous tests passed. At `023dbc3`, `cargo test --locked --test direct` rejected `Point` and `A::Tag`. All four tests passed at `fddccdd`.
- [Record layouts](../../../../src/backend/direct/records.rs) flatten constructor inputs in declaration order. The [emitter](../../../../src/backend/direct.rs) transfers fields together across branches, loop edges, saved values, calls and token dispatch. Calls use private globals only between sending and receiving the extra fields. Full unpacking moves all fields. A shared read copies just the selected copyable field. Consuming a field releases unselected strings.
- The [checker](../../../../src/checker/generic.rs) already keys concrete bodies by qualified definition and ordered input types. [Direct tests](../../../../tests/direct.rs) inspect the Wasm call targets and verify reuse for one type and separate functions for identical layouts in two modules. The CLI rejects duplicated owning labels, illegal shared reads, mismatched module types and noninteger exports before emission. It still rejects image fields.
- `f40136f` strengthened [the scalar fixture](../../../../tests/fixtures/direct-records.kf) and the nested discard loop after fault experiments. See the [CFUNotes](../../../evidence/ADV-BACKEND-013.json). The [lesson](../../../../docs/learning/phase-16.md#77--how-many-stack-items-is-a-record) and all four practice cases ran with correct and incorrect controls. Splitting the opening trace across an unbalanced return stack produced a diagnostic, now explained in the lesson.

## Check for Understanding

1. In `examples/records.kf` trace `score(3,7)` through `& Label.at` and `Label.text`. Why is the result 40 instead of 37? Which operation finally releases the string?
2. In `examples/generics.kf` both concrete `keep` signatures fit one Wasm integer. Why do they still need distinct bodies? How does `tests/direct.rs` prove that later calls reuse one body?
3. Which fields survive `Tags::Parcel.tag` in `project`? How could `unpack` still pass if a shared projection damaged its owner?
4. In `direct-records.kf` trace both coordinates across `8 9 Pair drop` and `execute`. What do the outputs 93 and 39 tell you about the missing transfer? Why would a missing result transfer behave differently?
5. Both `East::Tag` and `West::Tag` contain two integer leaves. Which ranges must the two selectors named `n` read? What would a cache keyed only by `Tag` get wrong?
6. In `discard-fields`, which discarded records own empty strings? Why can every numerical answer stay correct while memory grows on each iteration?
