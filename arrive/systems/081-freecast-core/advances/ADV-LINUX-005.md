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
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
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

## Check for Understanding

1. Which input registers and output pointer does the generated word receive?
2. Why must a zero divisor be checked before machine division?
3. Predict the result of 3 4 - after a parallel-copy bug swaps the cells.
4. What offset or alignment error might first appear inside a nested C helper call?
