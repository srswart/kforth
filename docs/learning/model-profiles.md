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

## 143 · Which failure can the checker explain?

Predict the one integer left by `2 5 9 outside-distance`. Now inspect Inkling's original single attempt. Decide whether the compiler received anything it could check and whether the separate oracle ran.

```sh
python3 - <<'PY'
import json
from pathlib import Path
row = json.loads(Path("docs/evaluations/lmstudio-20d/inkling/outside-distance-B.json").read_text())
reply = row["calls"][0]["response"]
print(reply["choices"][0], reply["usage"])
print(row["attempts"], row["winner"])
PY
```

<details><summary>Check the prediction against the evidence</summary>

The expected stack is `[3]` because 2 is three units below the interval. Inkling spent 2,048 completion tokens, of which the server classified 2,046 as reasoning. The finish reason was `length` and the body was empty. The attempt list is empty because decoding stopped before the first checker call. There was no selected word to execute on the oracle. A wrong integer at runtime would require an executable body.

For a counterexample, compare the reference and mutant in the [frozen plan](../evaluations/phase-20d-harder-public-plan.json) on `11 5 9`. The reference computes `max(5 − 11, 0) + max(11 − 9, 0) = 2`. The mutant reverses the second subtraction and returns 0. Here the checker has an executable candidate and an example that distinguishes the two.

</details>


### Try the same diagnosis on Qwen MLX

Predict whether the checker saw a rounding body or the oracle observed an incorrect integer. Inspect the actual completion, including its punctuation, before interpreting the score.

```sh
python3 - <<'PYCODE'
import json
from pathlib import Path
row = json.loads(Path("docs/evaluations/lmstudio-20d/qwen-mlx/nearest-five-B.json").read_text())
choice = row["calls"][0]["response"]["choices"][0]
print(choice["finish_reason"], repr(choice["message"]["content"]), row["attempts"])
PYCODE
```

<details><summary>Compare the decoder and runtime outcomes</summary>

The reply ended normally, but its Markdown fences prevented the decoder from supplying a candidate. The attempt list is empty. If you separately execute the inner line on −8, `abs` discards the sign and the word returns +10. Removing the fences repairs the format alone. The original scored observation stays a format failure. [Worked trace and evidence](../evaluations/phase-20d-lmstudio.md#qwen-mlx-at-2048-tokens)

</details>
