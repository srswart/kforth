---
advance:
  id: "ADV-LINUX-005"
  title: "Emit System V x86-64 integer commands"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "backend", "core"]
  started_at: "2026-12-21T19:14:26.747950+00:00"
  implementation_completed_at: ~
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
  status: in_progress
---

## Objective

Expose the proposed x86_64-linux-direct build target on matching x86-64 GNU/Linux hosts.

Depends on [ADV-LINUX-003](ADV-LINUX-003.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Lower the checked integer and control-flow operations to baseline x86-64 instructions. Implement frame homes, parallel stack moves, outgoing arguments, stack alignment and a shared failure epilogue. Handle signed division overflow, zero divisors, wrapping arithmetic, flag representation, shift bounds and hidden caller depth explicitly. Connect byte output and failure reporting to the command entry. Support file, library, project and trusted-bundle inputs and per-command help.

## Acceptance and evidence

Run the command smoke on native x86-64. Compare nested calls, large frames, loop joins, -2147483648 / -1 and invalid shifts with independently expected results and the Rust-native reference. Require division by zero to follow the language failure path. A noncommutative stack fixture must reject swapped operands.

## Risk and rollback

Gate x86-64 dispatch on the native integer suite and preserve a source diagnostic for unsupported reachable words.

## Observed result

The baseline System V emitter implements signed i32 arithmetic, guarded shifts, calls, loop joins, frame probing and indirect dispatch. Its six integer groups passed on x86-64 under QEMU. Re-run on physical x86-64 to close native integer qualification. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [src/backend/linux_direct/x86_integer.rs](../../../../src/backend/linux_direct/x86_integer.rs) and the linked evidence.

1. Predict -2147483648 divided by -1 in kforth. Why must an x86 signed divide handle that input explicitly or widen it?
2. Trace a subtraction with unequal operands from their stack homes through the emitted registers.
3. What would an unguarded x86 variable shift of 32 do, and which command exposes that error?
4. Why does a six-group pass under QEMU leave a native qualification item open?
