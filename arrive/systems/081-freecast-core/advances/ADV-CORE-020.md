---
advance:
  id: "ADV-CORE-020"
  title: "Start a runnable project and generate a checked word in the native terminal"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "packages", "repl", "synth"]
  started_at: "2026-12-21T10:28:00.819392+00:00"
  implementation_completed_at: "2026-12-21T11:32:03.551142+00:00"
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tdd:red-green", "tests:integration", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Use the installed terminal to start an application, discover its commands and install a checked model proposal in a running session.

## Behavioral Change

A fresh starter can be checked, tested and bundled with an empty dependency graph. Named help topics run before any I/O. The explicit terminal generation command uses the host's trusted model profiles and the existing verification gate.

## Planned Implementation Tasks

- [x] Preserve the explicit-caller project workflow.
- [x] Exercise scoped help and runnable starters through the installed command interface.
- [x] Verify both model protocols and run a real local model against an open REPL goal.

## Risk + Rollback

The starter uses create-only publication and recognizes an interrupted starter's canonical empty lock. The model command works on a draft and installs the accepted word transactionally. Existing strict evaluation and file-solve paths retain their original response framing.

## Evidence

The starter regression initially returned global usage. The new CLI, project and model tests exercise starter collisions, bundle round-trips, model rejection, stack preservation and both wire protocols. Qwen MLX generated a callable increment word over loopback. [Worked exercise](../../../../docs/learning/terminal-projects.md)

Both init spellings install the embedded [application guide](../../../../docs/llm-guide.md). The project integration test compares the installed bytes with the source, runs the guide's first example and exercises preservation of a customized copy. With the installed CLI the example printed 9 on native and WASI and returned 16 from the browser export on both Wasm backends. The WASI artifact ran with Node's Preview 1 host.

## Verification

The workspace suite passed 398 Rust tests. The 16 research-harness tests passed and the twelve 2,048-token MLX cells replayed exactly using the strict decoder. Strict Clippy, the Wasm compile check, ARRIVE plan and artifact validation passed. The installed CLI ran the starter assertion and preserved 42 after an attempted call to an open goal. One [observed CFUNote](../../../evidence/ADV-CORE-020.json) records the LM Studio response shape.

## Check for Understanding

1. Predict the stack after the [starter exercise](../../../../docs/learning/terminal-projects.md) loads `main`, calls it, solves `bump` and evaluates `4 bump`. Which steps push a value?
2. Trace `.ai bump local` from the [terminal](../../../../src/driver/terminal.rs) to [goal installation](../../../../src/repl/goals.rs). What must succeed before `bump` becomes callable?
3. A provider returns an increment surrounded by backticks. Which [decoder checks](../../../../src/synth/model.rs) still apply? Predict the session state after a well-framed proposal fails its example.
4. Follow the [initializer](../../../../src/packages/project.rs) on a machine with only the installed executable. Where do the guide's bytes come from? What happens if the destination already contains an annotated guide?
5. In the [application guide](../../../../docs/llm-guide.md), why do the native command and the browser call return different integers? Predict which tests fail if you replace multiplication with absolute value.
