# Model profiles in Phase 20D

## 140 · Which profile can send a request?

With `KFORTH_MODEL=local`, predict what happens to a goal that enumeration can solve, then to one that exhausts enumeration. Try a plain solve, a solve with `--model openai`, and a bare `--model` with the local profile's model ID changed after pinning. Exercise all three selection paths without credentials or a running model.

```sh
cargo test --locked --test model named_profiles_require_opt_in_and_preserve_the_trust_pin
```

<details><summary>Trace the selection</summary>

A plain solve ignores the selector. An enumerated winner ends the search with zero model calls. On exhaustion, only explicit opt-in permits fallback. The explicit name wins over the environment default and needs its own matching external pin. A changed model ID fails trust before reading the key. A bare flag with no default selects a legacy flat configuration. Named tables require a name.

</details>

## 141 · Does a listed model understand the request?

Predict the HTTP method and path for a loopback profile ending in `/v1/chat/completions`. Set `legacy_max_tokens = true` and lower the cap to 48. What changes if you choose Messages with the same override? In a simulated reply, 20 input tokens cost 3 nanodollars each and two output tokens cost 7 each. Predict the estimate before running the controls.

```sh
cargo test --locked --test model
```

<details><summary>Follow discovery through the gate</summary>

Offline inspection makes zero requests. With the exact listing pin, the probe sends one GET to `/v1/models`. A listed ID confirms visibility. A compatible Chat Completions service can then receive `max_tokens: 48` on a separate, explicitly trusted POST. Messages already uses that field and rejects the Chat-only override. The stub returns `7 +`, which changes the public example stack from 4 to 11. Replacing it with `8 +` leaves 12, so the same checker rejects it. The two formats report different usage field names. Both controls produce an estimate of 74 nanodollars.

</details>
