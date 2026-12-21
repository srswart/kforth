---
advance:
  id: "ADV-ARM64-003"
  title: "Qualify integer semantics and command output"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "runtime", "backend", "hosts"]
  started_at: "2026-12-21T17:46:34.214151+00:00"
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

The integer command milestone covers checked arithmetic, Unicode output, exit status and observable failures.

Depends on [ADV-ARM64-002](ADV-ARM64-002.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Lower comparisons, bit operations, checked shifts, wrapping arithmetic and widened division. Preserve the two-result stack order of /mod.
- [ ] Buffer output until success. Implement the existing result-on-stderr convention for commands which emitted text. Add a differential integer acceptance job on Apple Silicon.

## Acceptance and evidence

Run the integer baseline commands below. Compare stdout, stderr and exit code against native for ordinary and output-producing programs. Exercise -7 3 /mod, i32::MIN divided by -1, division by zero, a shift of 32, and a failure after staged output. Make a true flag of 1 or a reversed quotient/remainder fail the suite.

Run from the checkout on Apple Silicon. Run once with the current native reference, then with the proposed target after implementation. A missing target or a mismatch fails the command.

```sh
(
  set -eu
  target=${KFORTH_ACCEPT_TARGET:-native}
  results=$(mktemp -d)
  trap 'rm -rf "$results"' EXIT
  for pair in examples/math.kf:49 tests/fixtures/staged.kf:43 tests/fixtures/quotation.kf:42; do
    exe=$(kforth build "${pair%:*}" --target "$target")
    expected=${pair##*:}
    "$exe" > "$results/stdout" 2> "$results/stderr"
    printf '%s\n' "$expected" > "$results/expected"
    cmp "$results/expected" "$results/stdout"
    test ! -s "$results/stderr"
  done
)
```

## Risk and rollback

Keep integer output provisional if either byte stream or a failure observation differs. Preserve non-ARM build routes.

## Check for Understanding

1. Predict the stack for -7 3 /mod.
2. Where is a zero divisor checked before ARM division?
3. Where should the numeric result appear if the word emitted text?
4. Which case distinguishes true = -1 from true = 1?
