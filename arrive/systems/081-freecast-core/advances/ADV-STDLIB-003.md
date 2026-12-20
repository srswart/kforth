---
advance:
  id: "ADV-STDLIB-003"
  title: "Introduce bounded typed sequences with move semantics"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "checker", "runtime", "backend", "core", "syntax", "repl", "packages", "web", "hosts"]
  started_at: "2026-12-19T13:09:07Z"
  implementation_completed_at: 2026-12-20T10:45:51Z
  review_time_estimate_minutes: 180
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 102
  risk_flags: [public_api]
  evidence: ["tidy:preparatory", "tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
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

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/standard-library.md#sequences) · Follows [ADV-STDLIB-001](ADV-STDLIB-001.md)

Define an owned collection with a single checked element type and explicit capacity and work limits.

## Behavioral Change

Store integers or owned records, inspect length through a loan and remove a value by moving it out exactly once.

`sequence: Labels Label ;` introduces a nominal type and constructor taking a capacity. `Labels.push` and `Labels.pop` consume exclusive loans. `len` and `Labels.capacity` consume shared loans. `Labels.at` reads a copyable item through a shared loan. The sequence owns each inserted value until removal or disposal.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Define construction, insertion, access and removal effects. Fit removal to the current one-result convention using a temporary exclusive loan.
- [x] Represent element identity, nested ownership and cleanup in the checker, interpreter and both emitters. Specify behavior for cloning, transfer and retained-state budgets.

## Bug Fixes

During implementation the duplicate-name check described a sequence as a record. A [regression test](../../../../tests/sequences.rs) now checks errors for duplicate types and attempts to shadow a sequence operation.

## Risk + Rollback

A removed slot may still hold bits for a live owner. Never expose an element address. A shared indexed read requires a copyable element, and [cleanup](../../../../src/backend/direct/sequences.rs) visits only the live prefix. The slot limit never grows. Sequence owners cannot be cloned, nested or transferred between tasks. [Memory and work limits](../../../../docs/tech-direction/storage.md#bounded-sequences) cover both reserved slots and nested payloads.

The [Sequences module](../../../../stdlib/sequences.kf) is opt-in. Existing global words are unchanged. To withdraw support, remove the selectors and examples together with the declaration and matching checker, interpreter and emitter operations. Keep the shared named-type parser for records. Persisted projects are source files and can be reopened with a sequence-capable build.

## Evidence

- [x] `3 7 int-pair &mut Ints.pop swap & len nip` gives `[ 7, 1 ]`. Moving a nested label gives the CRC-32 of `é🙂` on both Wasm routes. The [REPL tests](../../../../tests/sequences.rs) recover the original text after failed removal and reject a second read. A record with two strings survives discarding the sequence and reusing string storage.
- [x] Reject mixed elements, distinct nominal types, implicit copies, explicit clones, shared reads of owned elements, mutation across a saved loan, invalid capacities and indices, empty pops and full pushes. Check retained reservations, one MiB of text, two MiB of buffers and restoration after errors. In [the fixture](../../../../tests/fixtures/sequence-work.kf), `leaves` completes 3,120 iterations, fails at 3,121 and permits the next call.
- [x] The initial five tests failed on the missing module and declaration. The editor test failed on the missing attachment button. The name-conflict test failed on the misleading diagnostic. Each passed after implementation. The separate preparatory refactor passed all 228 existing Rust tests.

## CI Evidence Notes

Local verification through `f9b5fb3`. `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (236), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4) and an offline `python3 dist/package.py` build passed.

`python3 tests/hosts.py` passed 64 programs, 20 rejections and one UI exclusion with 170 browser runs. Both new programs also passed on all four targets after the diagnostic fix. Native and WASI returned 7 and 42. The [example](../../../../examples/sequence-demo.kf) and fixture executed three and nineteen calls respectively on two instances of each Wasm build. `python3 tests/browser.py` passed 137 checks including 64 compiler byte comparisons. Offline downloads at widths 320 and 1280 matched the 1,917-byte CLI module. Touch was emulated. No hosted CI run was requested.

## Changes Made

The aggregate review score exceeds 60 because an operation shared by all targets touches each exhaustive match, host fixtures, the playground and the course. Review the commits in separate groups.

1. `fd0d070` shares named types between prompt and file parsing and reanchors the [earlier note](../../../evidence/ADV-CHECKER-014.json). `968898a` specifies the behavior with failing tests.
2. `133170a` implements the declaration, checking, storage, REPL, Rust generation and library. `ac35c48` fixes the fixture spelling. `60b9331` adds direct Wasm.
3. `cf5058f` and `eb04467` add editor and kit tests and implementation. `5f3cf8b` tests exact budgets and reuse. `f0e33a3` improves conflict diagnostics.
4. `8fe1726` and `f9b5fb3` document usage and limits. `4c93ac0` adds [Lesson 90](../../../../docs/learning/phase-18.md#90--who-owns-the-last-label) and four verified exercises. `b037cd2` records [five CFUNotes](../../../evidence/ADV-STDLIB-003.json). Next is [ADV-STDLIB-004](ADV-STDLIB-004.md).

## Check for Understanding

1. Trace `99 3 7 int-pair &mut Ints.pop swap & len nip` through [the library](../../../../stdlib/sequences.kf). Which two values change places at `swap`? What would `drop` leave in place of `nip`?
2. Two imported modules declare `pub sequence: Items i32 ;`. Where does [the checker](../../../../src/checker/records.rs) resolve `Items.push`? Why might a call still fail after you qualify the method?
3. Diagnose `2 Ints & >r &mut 7 Ints.push r> drop`. Where should the saved loan end? Follow a subsequent `& len` in [the interpreter](../../../../src/runtime/mod.rs) and explain when Rust can write its result back into the frame.
4. After two pushes into `8 Ints`, predict `& Ints.capacity` on the next line. What could change across a [snapshot](../../../../src/runtime/storage.rs) if the answer came from the vector allocator?
5. A popped label owns a string. Why does `Labels.at` fail even for index zero? Follow [direct Wasm cleanup](../../../../src/backend/direct/sequences.rs) when the sequence is discarded before the string is read.
6. In [the fixture](../../../../tests/fixtures/sequence-work.kf), derive the cost of `setup` and the largest successful `leaves` input. If capacity rises from two to three with the same two pushes, what is the new boundary? How could you distinguish a work failure from a retained-state failure?
