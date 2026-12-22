---
advance:
  id: "ADV-RUNTIME-014"
  title: "Select budget policy at the command or host entry"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "core", "backend", "arm64", "linux", "repl", "web"]
  started_at: "2026-12-22T05:31:06.189209+00:00"
  implementation_completed_at: "2026-12-22T06:14:50.108936+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Standalone commands can run beyond the interactive limit and can be built with an explicit finite limit.

Depends on [ADV-RUNTIME-013](ADV-RUNTIME-013.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Command entries own their instruction allowance

Default native, native-direct and WASI commands use unlimited instructions and starts. A finite override embeds a tagged unsigned 64-bit allowance and has its own artifact directory. A finite pure scalar program enters the managed charge path. Export, probe, debugger and staging entry policies remain hosted. The v2 command descriptor carries the limit, its tag and the resource-service flag independently.

## Acceptance and evidence

File, project and externally locked bundle cases pass at zero and above 32 bits. Invalid, repeated and overflowing overrides are rejected. A zero-step arithmetic command traps. The ninth live job fails, the 65th sequential command start succeeds, and the corresponding hosted start still fails. The old ABI marker fails to link and the last published command stays runnable. [Qualification report and commands](../../../../docs/evaluations/command-budgets.md) · [Runnable lesson](../../../../docs/learning/budget-policy.md)

## Risk and rollback

Keep each command shim, descriptor, ABI marker, archive and kit manifest together. The existing shared resource counters still govern their own limits.

## Check for Understanding

1. Predict the first result of `42` under zero steps. Which branch in `src/backend/mod.rs` makes a previously pure command charge?
2. Trace a limit of 4294967296 through `src/driver/build/mod.rs` and `command.c`. How does the descriptor distinguish that value from unlimited?
3. Why can a command start and join 65 tasks while its ninth simultaneous handle fails? Compare `reserve` with a hosted submission.
4. How would you detect an old archive in a new kit and verify the failed build preserved the last good file?
5. What should `--steps=unlimited` do on a public Wasm export build? Which pre-change export observations protect that decision?
