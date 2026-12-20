---
advance:
  id: "ADV-STDLIB-002"
  title: "Add UTF-8 text and checked byte-buffer helpers"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "checker", "runtime", "backend"]
  started_at: "2026-12-19T13:09:07Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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
  status: in_progress
---

## Objective

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/storage.md) · Follows [ADV-STDLIB-001](ADV-STDLIB-001.md)

Provide common text and byte operations with explicit units, loan duration and ownership costs.

## Behavioral Change

A caller can inspect UTF-8 byte counts and copy a bounded range without accidentally splitting a character or losing the source.

Proposed effects use byte counts. `Text::prefix ( String i32 -- String String )` keeps the original and copies a valid prefix. `Bytes::copy-range ( Buffer Buffer i32 i32 i32 -- Buffer Buffer )` takes source, destination, their respective offsets and count. Both ranges must fit before writing. At length, only a zero count fits. Failures discard the attempt. A nonempty transfer pays for the bytes copied and any first write to shared snapshot storage.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Specify proposed text-prefix and buffer-range effects, empty ranges and failure behavior. Separate byte offsets from Unicode boundaries and document allocations.
- [ ] Implement shared algorithms in kforth. Add only the checked primitives required for byte access and text construction, with equivalent interpreter and compiler paths.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A partial copy could mutate the destination before a bounds error. Validate ranges before mutation and withhold helpers that fail recovery tests.

## Evidence

- [ ] Check that the first two bytes of `"é!"` form a valid text prefix, the first byte alone fails, and an empty prefix works. Verify the original remains usable.
- [ ] Test a range ending exactly at buffer length, an overrun and overlapping loans. Inspect destination bytes and ownership after each failure.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. How many bytes does `"é!" string & len` report and what else remains?
2. Which checks in the buffer implementation can be reused for a text prefix and which are missing?
3. Why can a byte offset be in bounds yet invalid for a string?
4. How would you describe an operation that copies binary bytes without requiring UTF-8?
