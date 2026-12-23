---
advance:
  id: "ADV-CHECKER-022"
  title: "Distinguish missing values in generic words and map tallies"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "repl", "backend", "arm64", "linux", "stdlib", "web"]
  started_at: "2026-12-22T19:50:36.169261+00:00"
  implementation_completed_at: "2026-12-22T20:04:33Z"
  review_time_estimate_minutes: 45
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

Represent presence separately from the payload, including zero and empty text. Use a real map client to exercise the new type. Start with the [scoreboard exercise](../../../../docs/learning/options.md) and [worked answers](../../../../docs/learning/option-answers.md).

## Behavior and implementation

An option occupies one entry on the language stack. The checked payload type determines its copy rule. The checker specializes generic inputs and results through optional layers and applies the existing exhaustive match and loan rules. The interpreter stores an active value, the Rust emitter uses Rust's Option, direct Wasm reserves a tag and payload locals, and native-direct uses its aggregate runtime. Public integer export and worker transfer signatures retain their existing type limits.

`IntMap.find` performs one key search, charges for copying only on a hit and consumes its temporary loan and key. Shared lookup of an owned String would duplicate an owner, so `StringMap.find` fails checking. `Maps::tally` retains one key for `put`, which still performs its own search. Order, wrapping increment and update-at-capacity behavior carry forward.

## Verification

Before implementation the old compiler rejected the signature in `: present ( i32 -- ?i32 ) some ;`. The finished teaching exercise has ten assertions. Replacing `nip` with `drop` in the Some arm produced four wrong answers including a stored zero returning 99. Deleting the arm instead failed during generic specialization at the first call.

```sh
cargo test --workspace --locked -- --test-threads=1
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
cargo run --locked -- test docs/learning/options.kf --stdlib maps
cargo run --locked -- test tests/options/aggregates.kf --target wasm-direct --opt=1
```

The full Rust suite passed 446 tests with seven ignored. All ten teaching assertions and seven aggregate assertions passed in the interpreter, native, WASI, wasm, wasm-direct and arm64-macos-direct. The direct targets passed at both optimization levels. Linux ARM64 passed the same tests in Docker. For Linux x86-64 the local frontend emitted probe assembly, the ARM64 Linux toolchain cross-built the runtime, and the x86-64 linker built executables. Under emulation all 17 actual/expected pairs agreed at both levels. Physical x86-64 execution and its matching-host CLI were outside this check.

The existing word-frequency, map-demo and algorithm-work fixtures passed the four portable host checks. The static playground rebuilt, and the six-notebook browser path passed over HTTP and offline. The sixth notebook exercises a real map lookup, an owned optional label, and a generic fallback repair. [Regression tests](../../../../tests/options.rs) also cover generic mismatches, copy errors, failed REPL rollback and retained collection limits.

## Risk and rollback

The source type carries no public host ABI. Keep the checker, emitters, runtime archive and bundled Maps library at the same revision. An older compiler cannot check the new tally source. Revert these changes together to restore the earlier stdlib.

## Check for Understanding

1. In the first options cell in `web/lessons.js`, predict both results after inserting a red tally. Trace the key and count through `stdlib/maps.kf`. Where do the present and absent cases diverge?
2. What binds T in the notebook’s integer and String fallback checks? Follow a mismatched call from `tests/options.rs` into `src/checker/generic.rs` and identify the repeated binding.
3. In the fallback challenge, which of the three checks passes before the repair? Trace the two owners on entry to the Some arm in the String case. Which survives after the repair?
4. Follow the native map operation into `crates/kforth-arm64-runtime/src/aggregates.rs`. What would happen to a present key if a new caller sent a previously unused mode to the old read entry point?
5. A map stores optional counts. Predict the match payload and final integer for each of its three presence states in `tests/options/aggregates.kf`. How does the ownership rule from the label cell affect a shared lookup of optional Strings?
