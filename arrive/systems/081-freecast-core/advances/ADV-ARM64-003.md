---
advance:
  id: "ADV-ARM64-003"
  title: "Qualify integer semantics and command output"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "runtime", "backend", "hosts"]
  started_at: "2026-12-21T17:46:34.214151+00:00"
  implementation_completed_at: "2026-12-21T18:07:41.702272+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tdd:red-green", "tests:integration", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

The integer command milestone covers checked arithmetic, Unicode output, exit status and observable failures.

Depends on [ADV-ARM64-002](ADV-ARM64-002.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The integer lowerer emits wrapping operations, all-bits-set comparisons, checked shifts and widened signed division. The command shim encodes Unicode scalars, stages up to 8192 bytes and publishes output on success. Failed inner calls propagate a status and byte site.

## Implementation tasks

- [x] Lower comparisons, bit operations, checked shifts, wrapping arithmetic and widened division. Preserve the two-result stack order of /mod.
- [x] Buffer output until success. Implement the existing result-on-stderr convention for commands which emitted text. Add a differential integer acceptance job on Apple Silicon.

## Acceptance and evidence

The first integer gate rejected division and output operations. The completed Apple Silicon differential gate checks exit codes, exact success streams, and the shared reason for a language failure. NUL and four-byte UTF-8 output survive publication. Exactly 8192 bytes succeed. An extra byte, an invalid scalar, division by zero and invalid shift counts discard pending output and exit 101. Modified copies of generated assembly exposed both negative controls. The mask returned 0 after changing true to 1, and the signed division expression returned −1 after exchanging its result slots. The unmodified commands returned 42 and 1.

Run `cargo build --locked && python3 tests/arm64_macos/integer.py -v` on Apple Silicon. [Executable acceptance tests](../../../../tests/arm64_macos/integer.py) · [Worked exercise](../../../../docs/learning/arm64-integer.md)

Run the fixture smoke loop from the checkout with the current CLI on PATH. Set `KFORTH_ACCEPT_TARGET=arm64-macos-direct` to select the new target.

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

1. Predict each stack in `-7 3 /mod -`. Which output slot receives the remainder in [integer.rs](../../../../src/backend/arm64_macos/integer.rs)?
2. Follow `-2147483648 -1 /` and then `1 0 /` through division lowering. Where does widening matter and which path reaches the command shim with a failure?
3. Predict stdout, stderr and exit for `65 emit 42` and `65 emit 1 0 /` in [the exercise](../../../../docs/learning/arm64-integer.md). Which buffer carries the A?
4. How would `IF` and `42 and` respond differently to a faulty true value of 1? Name the instruction and the test that distinguish them.
