---
advance:
  id: "ADV-CHECKER-021"
  title: "Check named alternatives and handle typed decimal errors"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "repl", "backend", "arm64", "linux", "stdlib", "web", "hosts"]
  started_at: "2026-12-22T19:15:16.888251+00:00"
  implementation_completed_at: "2026-12-22T19:26:55Z"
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

Let a single stack value describe a successful parse or a typed failure. A caller can inspect the exact alternative in the REPL, then consume it in a word whose arms the checker verifies. [Exercise](../../../../docs/learning/tagged-enums.md) · [Answers](../../../../docs/learning/tagged-enum-answers.md)

## Behavior and implementation

`enum:` introduces a nominal type with qualified constructors. The checker validates each arm and lowers the match through the same branch and loan joins as IF. Only the active payload moves. Record and enum declarations retain distinct dictionary origins, so the record projector cannot expose an enum tag.

The interpreter and native-direct use aggregate storage for the discriminant and active payload. Rust emission uses a Rust enum. Direct Wasm reserves integer locals for the tag and widest copyable payload and diagnoses declarations requiring owned enum cleanup. Enums have no exported representation or worker transfer layout. Generic result types and early-return syntax are separate design decisions.

## Verification

The first decimal example failed on the old compiler at the unknown `parse-decimal-result`. The final fixture has ten assertions covering success values, signed limits, malformed text, overflow, precedence and an explicit fallback. Replay on a matching host:

```sh
cargo test --workspace --locked -- --test-threads=1
cargo run --locked -- test examples/decimal-result.kf --stdlib text
cargo run --locked -- test examples/decimal-result.kf --stdlib text --target wasm-direct --opt=1
cargo run --locked -- test docs/learning/tagged-reply.kf --target native
python3 web/build.py
python3 tests/learning_path.py
```

The decimal suite passed in the interpreter and the native, wasi, wasm, wasm-direct and arm64-macos-direct runners. Both optimization levels passed on direct Wasm and Apple Silicon. On AArch64 GNU/Linux both native-direct levels passed all ten, plus the three owned-String cases. On x86-64 the emulated Rust compiler failed to start. The macOS frontend emitted the x86-64 probe assembly, the AArch64 Rust toolchain cross-built the current runtime archive, and the Debian x86-64 C linker produced the probe executables. All ten decimal and three String actual/expected pairs agreed under emulation at each level. This exercises the x86-64 generated code and runtime. Matching-host CLI publication on physical x86 hardware remains unqualified by this run.

The owned fixture also passed on the interpreter, Rust targets, and Apple native-direct. Direct Wasm rejects its declaration. The browser replay ran each example, failed and repaired each challenge, and reached the capstone in both offline and HTTP builds.

The full workspace suite passed 440 tests with seven ignored. Formatting and strict Clippy passed. The portable host runner also replayed the three public decimal exports and the existing ranges example on fresh browser instances from both Wasm emitters.

## Risk and rollback

The largest compatibility risk is the previously legal word name `match`. Both an ordinary call and an exported name have regression coverage. To roll back this pilot, revert the parser, checker, target, Text and notebook changes together. The earlier decimal record and flag API remains available to callers.

## Check for Understanding

1. In `examples/decimal-result.kf`, predict both stack entries just before `nip` when the caller supplies a fallback of 7 and successfully parses zero.
2. Follow `MATCH WHEN` through `src/syntax/mod.rs`. How can an existing word named `match` still be called and exported?
3. Follow an owned Reply.Text through `match_arms` and the runtime. Which instruction moves the String and what prevents moving the Reply while a loan remains on the return stack?
4. In the notebook, both error arms originally returned 1. Which example distinguishes that mistake from deleting a WHEN? Explain where each failure is detected.
5. Add an unused Image variant. Why does the emitted Rust module need its image type before any constructor runs? Which target currently rejects that declaration?
