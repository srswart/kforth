# Model profiles in Phase 20D

## 140 · Which profile can send a request?

With `KFORTH_MODEL=local`, predict what happens to a goal that enumeration can solve, then to one that exhausts enumeration. Try a plain solve, a solve with `--model openai`, and a bare `--model` with the local profile's model ID changed after pinning. Exercise all three selection paths without credentials or a running model.

```sh
cargo test --locked --test model named_profiles_require_opt_in_and_preserve_the_trust_pin
```

<details><summary>Trace the selection</summary>

A plain solve ignores the selector. An enumerated winner ends the search with zero model calls. On exhaustion, only explicit opt-in permits fallback. The explicit name wins over the environment default and needs its own matching external pin. A changed model ID fails trust before reading the key. A bare flag with no default selects a legacy flat configuration. Named tables require a name.

</details>
