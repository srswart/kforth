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

## 142 · Which experiment owns the answer?

For the public goal with one shown example `0 adjust -> 1`, predict the result of `1+` and `drop 1` on a stack containing 37. Run the two public stubs with the exploratory profile. This exercise stays offline.

```sh
cargo build --release --locked --example synthesis_trial
python3 tests/synthesis/experiment.py prepare tests/synthesis/openai-exploratory.json --exercise
python3 -m unittest discover -s tests/synthesis -p test_hosted.py
```

<details><summary>Check the score and the budget</summary>

The first body leaves 38. The second leaves 1. Both pass the shown example, so the separate oracle records one solved control and one false acceptance. Replay must reproduce the request settings as well as the winner. Change the output cap and the old prompt fails comparison. The exploratory profile cannot register a formal comparison. In a formal run B permits 48 hosted calls, C permits 384 and D permits at most 384 more. Eight hundred and sixteen calls is an upper bound. Enumeration can end D before dispatch, and each dispatch must independently fit the remaining spending authorization.

</details>
