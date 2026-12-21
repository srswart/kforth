# Phase 20D · LM Studio on the six harder public controls

**Qwen MLX completed all 24 trials and solved 0/6 in each condition at both caps.** Twenty replies exhausted their cap with empty bodies. Four returned the same fenced rounding code. Tripling the cap increased total request time from 5 min 12 s to 14 min 21 s without changing any verdict. All 24 trials replayed exactly.

At 2,048 tokens, both GGUF models solved **0/6** in each condition. Inkling returned empty bodies on all 12 calls. Qwen reached the checker on signed rounding but lost the sign. At 6,144 tokens neither model recorded a solve. Transport failures limited Inkling’s higher-cap comparison, and Qwen’s was paused for a runtime switch.

## Qwen MLX at 2,048 tokens

`qwen4-35b-a3b-mlx` is the 4-bit MLX package from lmstudio-community. It ran with an 8,192-token context. The GGUF package used Q4_K_M, a 32,512-token context and explicit low reasoning effort. LM Studio exposed no reasoning-effort selector for MLX, so the MLX requests used the server default throughout. [MLX freeze](lmstudio-20d/qwen-mlx/freeze.json) · [GGUF freeze](lmstudio-20d/qwen/freeze.json)

| Control | B verdict | B calls · in/out tokens · s | C verdict | C calls · in/out tokens · s |
| --- | --- | ---: | --- | ---: |
| outside-distance | Truncated | 1 · 417/2048 · 33.8 | Truncated | 1 · 417/2048 · 26.3 |
| nearest-five | No parseable body | 1 · 383/1682 · 21.4 | No parseable body | 1 · 383/1682 · 21.4 |
| weighted-length | Truncated | 1 · 439/2048 · 26.4 | Truncated | 1 · 439/2048 · 26.3 |
| header-value | Truncated | 1 · 381/2048 · 26.6 | Truncated | 1 · 381/2048 · 26.2 |
| weighted-radius | Truncated | 1 · 416/2048 · 26.4 | Truncated | 1 · 416/2048 · 26.0 |
| apply-twice | Truncated | 1 · 341/2048 · 26.0 | Truncated | 1 · 341/2048 · 25.8 |

B and C each solved **0/6**. Each used 2,377 input and 11,922 output tokens in six calls, including 11,906 reported reasoning tokens. Summed request time was **160.5 s** in B and **151.8 s** in C. The corresponding GGUF times were 201.4 s and 189.7 s. Across both conditions MLX used about 20% less request time (312.4 s versus 391.1 s). This measures the observed runs with different replies, request counts, packaging, context and reasoning settings. All 12 MLX cells replayed exactly offline.

Ten MLX replies truncated and two ended normally with Markdown fences. None reached the checker, so no separate oracle ran and neither correct behavior nor execution-token use was demonstrated on `apply-twice`. There were zero transport failures.

**Worked example.** The fenced line returned for `nearest-five` was `abs 2 + 5 / 5 *`. Its original verdict is a response-format failure. In a separate diagnostic, the scorer executed just the inner line. Starting at −8, `abs` leaves 8, addition gives 10, division gives 2 and multiplication restores +10. The required answer is −10. Repair C stopped at the same format failure on its first call. [Original MLX reply](lmstudio-20d/qwen-mlx/nearest-five-B.json)

## Qwen MLX at 6,144 tokens

Only the output cap changed between the two MLX runs. All initial system and user messages also matched their corresponding GGUF controls. [Higher-cap MLX freeze](lmstudio-20d/qwen-mlx-6144/freeze.json)

| Control | B verdict | B calls · in/out tokens · s | C verdict | C calls · in/out tokens · s |
| --- | --- | ---: | --- | ---: |
| outside-distance | Truncated | 1 · 417/6144 · 82.1 | Truncated | 1 · 417/6144 · 82.0 |
| nearest-five | No parseable body | 1 · 383/1682 · 21.2 | No parseable body | 1 · 383/1682 · 21.0 |
| weighted-length | Truncated | 1 · 439/6144 · 81.4 | Truncated | 1 · 439/6144 · 81.6 |
| header-value | Truncated | 1 · 381/6144 · 82.0 | Truncated | 1 · 381/6144 · 81.3 |
| weighted-radius | Truncated | 1 · 416/6144 · 83.0 | Truncated | 1 · 416/6144 · 81.8 |
| apply-twice | Truncated | 1 · 341/6144 · 82.6 | Truncated | 1 · 341/6144 · 81.4 |

B and C each solved **0/6** with six calls, 2,377 input tokens and 32,402 output tokens per condition. LM Studio classified 32,386 of those output tokens per condition as reasoning. Request times totaled 432.3 s for B and 429.1 s for C. The same five controls truncated in both conditions. Rounding returned the same fenced line as at 2,048. No transport failures occurred. No proposal reached the checker or oracle, so the frozen stopping rules ended each repair-enabled trial after its initial call. On `apply-twice`, correct output and execution-token use both remain undemonstrated. All 12 cells replayed exactly.

## Qwen GGUF at 2,048 tokens

The loaded model was `qwen/qwen4-35b-a3b`, GGUF Q4_K_M, with a 32,512-token context. [Settings and prompt digests](lmstudio-20d/qwen/freeze.json)

| Control | B verdict | B calls · in/out tokens · s | C verdict | C calls · in/out tokens · s |
| --- | --- | ---: | --- | ---: |
| outside-distance | Truncated | 1 · 417/2048 · 41.0 | Truncated | 1 · 417/2048 · 35.8 |
| nearest-five | Rejected (Withheld) | 1 · 383/1420 · 26.7 | Rejected (Withheld) | 2 · 784/1968 · 33.8 |
| weighted-length | Truncated | 1 · 439/2048 · 37.7 | Truncated | 1 · 439/2048 · 33.4 |
| header-value | No parseable body | 1 · 381/941 · 18.8 | No parseable body | 1 · 381/941 · 16.1 |
| weighted-radius | Truncated | 1 · 416/2048 · 39.0 | Truncated | 1 · 416/2048 · 38.1 |
| apply-twice | Truncated | 1 · 341/2048 · 38.2 | Truncated | 1 · 341/2048 · 32.5 |

**Totals.** B solved 0/6 in six requests (2,377 input tokens, 10,553 output tokens, 201.4 s). C solved 0/6 in seven requests (2,778 input, 11,101 output, 189.7 s). Eight cells truncated. Both header replies ended normally but enclosed the code in backticks, which the frozen body-only decoder rejects. Both rounding cells reached the checker. There were zero transport failures and no selected bodies to score on the separate oracle. All 12 cells replayed exactly. For `apply-twice`, neither correct behavior nor token use was demonstrated in either condition.

**Worked example.** Qwen proposed `dup 0< if negate then 2 + 5 / 5 *`. With input −8 the branch leaves 8. Adding 2 gives 10, and dividing and multiplying by five returns +10. The required output is −10. The shown positive examples hide the sign error. The withheld example rejects it and the repair repeats it. A separate diagnostic run of the scorer confirmed that this body returns +10. [Original and repair responses](lmstudio-20d/qwen/nearest-five-C.json)

## Qwen GGUF at 6,144 tokens · paused for the MLX switch

Five of twelve GGUF cells finished. Three truncated, and both rounding cells failed the withheld example. B solved 0/3 completed controls and C solved 0/2. All five replayed exactly offline. The repair-enabled `weighted-length` request was interrupted after dispatch. Its request digest survives, but no response, usage or score was recorded. The final three goals were never dispatched in either condition, so both `apply-twice` verdicts are unassessed. [Frozen GGUF settings](lmstudio-20d/qwen-6144/freeze.json)

| Control | B verdict | B calls · in/out tokens · s | C verdict | C calls · in/out tokens · s |
| --- | --- | ---: | --- | ---: |
| outside-distance | Truncated | 1 · 417/6144 · 118.4 | Truncated | 1 · 417/6144 · 137.0 |
| nearest-five | Rejected (Withheld) | 1 · 383/1420 · 37.3 | Rejected (Withheld) | 2 · 784/1968 · 44.4 |
| weighted-length | Truncated | 1 · 439/6144 · 188.6 | Interrupted | — |
| header-value | Unstarted | — | Unstarted | — |
| weighted-radius | Unstarted | — | Unstarted | — |
| apply-twice | Unstarted | — | Unstarted | — |

Across completed cells, B used 1,239 input and 13,708 output tokens in 344.3 s. C used 1,201 input and 8,112 output tokens in 181.5 s. These totals exclude the interrupted call.

## Inkling at 2,048 tokens

Server model `thinkingmachines/inkling-2-mini`, GGUF Q4_K_M, 8,192-token loaded context. Each duration covers the local completion request. Input and output are server-reported token counts, including reasoning in output. [Settings and prompt digests](lmstudio-20d/inkling/freeze.json)

| Control | B verdict | B calls · in/out tokens · s | C verdict | C calls · in/out tokens · s |
| --- | --- | ---: | --- | ---: |
| outside-distance | Truncated | 1 · 481/2048 · 167.7 | Truncated | 1 · 481/2048 · 168.7 |
| nearest-five | Truncated | 1 · 437/2048 · 171.4 | Truncated | 1 · 437/2048 · 161.8 |
| weighted-length | Truncated | 1 · 519/2048 · 145.0 | Truncated | 1 · 519/2048 · 125.7 |
| header-value | Truncated | 1 · 449/2048 · 150.8 | Truncated | 1 · 449/2048 · 151.1 |
| weighted-radius | Truncated | 1 · 505/2048 · 167.0 | Truncated | 1 · 505/2048 · 160.7 |
| apply-twice | Truncated | 1 · 397/2048 · 167.4 | Truncated | 1 · 397/2048 · 149.6 |

**Totals.** Single attempt 0/6, repair enabled 0/6. Each condition made six calls and consumed 2,788 input and 12,288 output tokens, including 12,276 classified as reasoning. Request times summed to 969.3 s for B and 917.6 s for C. All 12 replies were truncated with empty content. There were zero transport failures, checker rejections or wrong oracle outputs. For `apply-twice` in both conditions, correct result **not demonstrated** and requested technique **not demonstrated**. No body reached the checker. All **12/12** cells replayed exactly offline.

**Worked example.** On `outside-distance` the expected answer to `2 5 9` is 3. In B the model returned an empty body with finish reason `length`. It used 2,048 output tokens, including 2,046 reported reasoning tokens. The checker received no candidate, and the separate oracle had no winner to run. C independently reached the same stopping point. Inspect both outcomes in [Lesson 143](../learning/model-profiles.md#143--which-failure-can-the-checker-explain).

## Inkling at 6,144 tokens

The follow-up uses 6,144 output tokens, three times the matched cap. At 2,048 tokens the first eight completed cells, covering arithmetic and ownership, all truncated. The largest measured prompt in those cells was 519 tokens. The loaded context leaves 2,048 tokens for the prompt at the higher cap. Each cap gets its own freeze, result directory and offline replay. The published GPT runs only supply the 2,048-token comparison. [Higher-cap freeze](lmstudio-20d/inkling-6144/freeze.json)

| Control | B verdict | B calls · in/out tokens · s | C verdict | C calls · in/out tokens · s |
| --- | --- | ---: | --- | ---: |
| outside-distance | Truncated | 1 · 481/6144 · 557.3 | Truncated | 1 · 481/6144 · 567.2 |
| nearest-five | Transport failure | 1 · unknown · 267.8 | Transport failure | 1 · unknown · 1.0 |
| weighted-length | Transport failure | 1 · unknown · 0.0 | Transport failure | 1 · unknown · 0.0 |
| header-value | Transport failure | 1 · unknown · 0.0 | Transport failure | 1 · unknown · 0.0 |
| weighted-radius | Transport failure | 1 · unknown · 0.0 | Transport failure | 1 · unknown · 0.0 |
| apply-twice | Transport failure | 1 · unknown · 0.0 | Transport failure | 1 · unknown · 0.0 |

Only `outside-distance` returned completions at the higher cap. Both consumed 6,144 output tokens, including 6,142 reasoning tokens, and returned empty bodies. The next ten requests received HTTP 400 during the model switch. Their token usage and the server’s detailed reason are unknown. No transport retry was made. Across the six scheduled goals in each condition, zero solves were observed. Five goals in each condition yielded no model response, including `apply-twice`, where both behavior and technique are unassessable. The two completed responses and ten transport failures all replayed exactly. Recorded dispatch time totaled 825.1 s in B and 568.3 s in C.

## Method

The checkout began at `1cd63b1`. Each model gets two independent runs per goal. B allows one request. C starts fresh and allows up to eight, stopping at acceptance, an unparseable response, a repeated request, transport failure or the harness limit. The checker uses the original shown and withheld examples. Only after selecting a winner does the separate scorer run its oracle. A behavioral solve requires both. For `apply-twice`, inspect both branches independently for a selected execution token used twice. That verdict cannot trigger repair. [Frozen tasks and oracles](phase-20d-harder-public-plan.json) · [Technique rubric](phase-20d-gpt55-dispatch-rerun-plan.json)

The research adapter sends the harness messages directly to `http://127.0.0.1:1234/v1/chat/completions`. Both conditions use temperature zero and the designated output cap. GGUF requests specify low reasoning effort. The MLX instance advertises no reasoning options, so its requests omit that field. Each freeze includes the local instance configuration, quantization, plan digest and six initial request digests. Repair requests depend on prior replies, so their digests are written immediately before dispatch. LM Studio advertises reasoning capabilities and defaults. Its completion replies do not independently attest the sampler or reasoning effort actually used. Other sampling settings inherit server defaults. The adapter retains the body exactly as returned, finish reason, usage and elapsed time, and omits separate reasoning text. [Research adapter](../../tests/synthesis/lmstudio_public.py)

Before inference, all six references passed both gate and oracle and all six mutants failed the oracle. Offline reconstruction of GPT-4.1 reproduced all 12 cap-matched cells, including the 18 request digests and the rejection diagnostics. The 16 synthesis regression tests passed.

## Published comparison at 2,048 tokens

| Model | B, behavioral | B, technique required | C, behavioral |
| --- | ---: | ---: | --- |
| GPT-4.1 | 0/6 | 0/6 | 0/6 |
| GPT-5.5 | 6/6 | 5/6 | 5 solved, 1 transport failure |

GPT-5.5's first dispatch body called the words directly. Its independent repair rerun for that control scored 0/1. The original transport failure is still part of the published result. These exploratory observations contribute zero formal cells. Phase 20E remains on hold. [Published review](phase-20d-model-review.md)

## Investigating the zero scores

The six run directories contain 65 completed observations, including ten HTTP failures. A request digest is the only evidence for the interrupted GGUF call. The replay commands below work offline without LM Studio or model weights.

Two saved requests help distinguish missing context from a response that never reached the checker. The rounding prompt explicitly requires symmetric negative behavior, but both shown examples are positive. The dispatch prompt explains that `execute` invokes a quoted word, but its vocabulary and worked examples omit the syntax for obtaining that token. Neither omission explains an empty completion on its own. [Rounding request and reply](lmstudio-20d/qwen-mlx/nearest-five-B.json) · [Dispatch request and reply](lmstudio-20d/qwen-mlx/apply-twice-B.json)

Three proposed diagnostics would isolate those questions. First, send a trivial increment goal through the same harness and check whether a bare body reaches the checker. Then repeat rounding with one fresh negative example. Separately, repeat dispatch with an unrelated example of quoting and executing a word. Keep each comparison at one cap and record whether a body was returned, accepted, and correct on the oracle. These follow-ups have not been run.

## Reproduce from the repository root

Build the driver and check the harness once. Offline replay reads the original evidence and performs zero inference requests.

```sh
cargo build --release --locked --example synthesis_trial
python3 -B -m unittest discover -s tests/synthesis
python3 -B tests/synthesis/lmstudio_public.py replay docs/evaluations/lmstudio-20d/qwen-mlx
python3 -B tests/synthesis/lmstudio_public.py replay docs/evaluations/lmstudio-20d/qwen-mlx-6144
python3 -B tests/synthesis/lmstudio_public.py replay docs/evaluations/lmstudio-20d/qwen
python3 -B tests/synthesis/lmstudio_public.py replay docs/evaluations/lmstudio-20d/qwen-6144 --completed-only
python3 -B tests/synthesis/lmstudio_public.py replay docs/evaluations/lmstudio-20d/inkling
python3 -B tests/synthesis/lmstudio_public.py replay docs/evaluations/lmstudio-20d/inkling-6144
```

For an independent repeat, load the named instance in LM Studio and choose a fresh output directory. A repeat preserves the original observations and can produce different responses.

```sh
python3 -B tests/synthesis/lmstudio_public.py collect docs/evaluations/lmstudio-20d/qwen-mlx-repeat --model qwen4-35b-a3b-mlx
python3 -B tests/synthesis/lmstudio_public.py collect docs/evaluations/lmstudio-20d/qwen-mlx-6144-repeat --model qwen4-35b-a3b-mlx --cap 6144
python3 -B tests/synthesis/lmstudio_public.py collect docs/evaluations/lmstudio-20d/qwen-repeat --model qwen/qwen4-35b-a3b
python3 -B tests/synthesis/lmstudio_public.py collect docs/evaluations/lmstudio-20d/qwen-6144-repeat --model qwen/qwen4-35b-a3b --cap 6144
python3 -B tests/synthesis/lmstudio_public.py collect docs/evaluations/lmstudio-20d/inkling-repeat --model thinkingmachines/inkling-2-mini
python3 -B tests/synthesis/lmstudio_public.py collect docs/evaluations/lmstudio-20d/inkling-6144-repeat --model thinkingmachines/inkling-2-mini --cap 6144
```
