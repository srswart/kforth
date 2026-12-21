# Phase 20D OpenAI evaluation preparation

**Disposition on 2026-12-21: hold Phase 20E.** The two dated models below were visible through authenticated, read-only OpenAI metadata requests. Preparation incurred zero completion charges. Formal observations collected: **0/480**.

| Use | Model and settings | Evidence available |
| --- | --- | --- |
| Proposed formal primary D | `gpt-4.1-2025-04-14`, temperature 0, 48 output tokens | Snapshot lookup and native model listing succeeded. |
| Separate exploratory candidate | `gpt-5.5-2026-04-23`, low reasoning effort, temperature omitted, 48 total output tokens | Snapshot lookup succeeded. The public comparisons below exercised 48- and 2,048-token output caps. |

Both profiles replayed the same public correct body and false acceptance with synthetic responses. The formal collector also replayed a 480-cell synthetic matrix with a different registered fixture ID and nondefault per-model caps. These are machinery checks. The [local pilot](phase-20d.md) remains the baseline on its 48 synthetic goals: enumeration and both hybrids solved 24/48, each standalone model solved 0/48, five of 29 accepted bodies failed independent tests, and 336/336 local runs replayed exactly.

## Formal collection prerequisites

1. Assemble a new restricted corpus with 16 goals in each of the three strata. Obtain independently human-written oracle cases and human validation of the intended answer and a plausible mutant for each goal. Verify exclusions against both earlier private trials, the original pilot, and the [published harder goals and oracles](phase-20d-harder-public-plan.json).
2. The user approved a **$5 USD total ceiling** for the Phase 20D OpenAI evaluation on 2026-12-21. Use the remaining budget when registering a run. After the dispatch rerun below, $4.553788 is available conservatively, so the current whole-dollar collector can register up to $4. Review the [formal profile](../../tests/synthesis/openai-profiles.json), exact snapshot, disclosure terms and current token prices before freezing. The ledger needs approved integer nanodollars per input and output token and reserves worst-case cost before each dispatch. The ceiling may stop collection early.
3. Freeze the fresh formal corpus, approval and settings using the [collector commands](../../tests/synthesis/README.md#register-a-separate-formal-comparison). Retain the new seal externally and authorize that seal only after review. Credentials stay in the runtime. A replacement primary requires separate preregistration before sampling.
4. Collect the shared A baseline and matched B–D conditions on both pinned local models and the hosted primary. Replay all 480 cells, verify the separate oracle verdicts, and apply the existing rule to primary D alone. A go requires at least 29/48 solved, at most 5% wrong among accepted bodies, complete evidence and exact replay.

## Exploratory comparison

On December 21, 2026, the two dated snapshots ran the same three public controls in condition B (one attempt) and C (up to eight attempts). Both used standard Chat Completions and a 48-token output cap. GPT-4.1 used temperature zero. GPT-5.5 used low reasoning effort and omitted temperature. We froze the public goals and model settings before dispatch, checked each oracle against a known answer and a mutant, and replayed all 11 returned responses offline. The twelfth dispatch returned HTTP 400 without usage and was not retried. The [per-call evidence](phase-20d-public-openai.json) includes the plan, selected bodies, usage and cost arithmetic.

| Public control | GPT-4.1 single attempt | GPT-4.1 with repair | GPT-5.5 single attempt | GPT-5.5 with repair |
| --- | --- | --- | --- | --- |
| Increment, one shown example | Solved, `1+` | Solved, `1+` | Output limit | Output limit |
| Increment, with a withheld example | Solved, `1+` | Solved, `1+` | Output limit | Output limit |
| Add seven, worked example | Solved, `7 +` | Solved, `7 +` | HTTP 400 | Output limit |

GPT-4.1 returned an oracle-correct body on its first call in all six cells. Each of GPT-5.5’s five returned responses used all 48 tokens for reasoning, leaving no body for the checker or for repair. The harness stops on truncation. This comparison covers two increment variants and one addition task. It measures usefulness at the selected cap and gives no estimate at a larger reasoning budget.

### Pricing and shared budget

Before dispatch we checked standard USD rates per million tokens in two catalogs that cite OpenAI pricing. The provider documentation site was inaccessible from this environment. At these short context lengths, GPT-4.1 was $2 input, $0.50 cached input and $8 output. GPT-5.5 was $5 input, $0.50 cached input and $30 output. Reasoning tokens count as output. All returned calls reported the default tier and zero cached tokens. [LiteLLM snapshot rates](https://github.com/BerriAI/litellm/blob/c88f817e5b1b7d5bfa7cfb1a1c6a36c134dcf4d9/model_prices_and_context_window.json) · [GPT-4.1 catalog](https://github.com/anomalyco/models.dev/blob/6e220d20226d590e3636b6b8adfbba1886a5cb6f/providers/openai/models/gpt-4.1.toml) · [GPT-5.5 catalog](https://github.com/anomalyco/models.dev/blob/6e220d20226d590e3636b6b8adfbba1886a5cb6f/providers/openai/models/gpt-5.5.toml)

| Model | Input tokens | Output tokens | Estimated fee from reported usage |
| --- | ---: | ---: | ---: |
| GPT-4.1 | 1,150 | 12 | $0.002396 |
| GPT-5.5 | 955 | 240 | $0.011975 |

The 11 responses account for **$0.014371**. The ledger retains the full **$0.086440** reservation for the HTTP 400 because that dispatch supplied no usage. That left **$4.899189** available before the higher-cap rerun against the shared $5 ceiling. The reserve is an allowance for unknown billing. Actual invoice charges have not been reconciled.

### GPT-5.5 rerun with 2,048 output tokens

GPT-5.5 solved all six cells on the first call after increasing its cap from 48 to 2,048. The snapshot, public goals, prompts, low reasoning effort, service tier, scorer and repair rules matched its earlier run. Both increment controls produced `1+` and the add-seven control produced `7 +` in each condition. These were also the bodies selected by GPT-4.1. All six GPT-5.5 results replayed exactly offline. [Frozen rerun settings, responses, usage and ledger](phase-20d-public-gpt55-2048.json)

| Snapshot and cap | Solved on first call | Input tokens | Output tokens | Reasoning tokens within output | Estimated cost |
| --- | ---: | ---: | ---: | ---: | ---: |
| GPT-4.1, 48 (earlier run) | 6/6 | 1,150 | 12 | 0 | $0.002396 |
| GPT-5.5, 2,048 | 6/6 | 1,144 | 392 | 326 | $0.017480 |

GPT-5.5 used 59–74 output tokens per completed call. Every call used more than the old 48-token cap. The rerun establishes that 2,048 was sufficient for these three small controls. The minimum sufficient cap and performance on harder goals remain open.

Estimated fees from reported usage through the higher-cap rerun totaled **$0.031851**. Carrying forward **$0.086440** for the earlier HTTP 400 left **$4.881709** available under the single $5 ceiling.

### Harder public controls across three areas

Six new public goals were frozen in commit `6b6cbe2` before sampling. Each had three gate examples, a separate set of scoring cases, a known solution and a plausible faulty body. All six known solutions passed and all six faulty bodies failed the scorer. Both models saw identical initial message content for each goal. GPT-4.1 retained temperature zero and a 48-token cap. GPT-5.5 retained low reasoning effort and a 2,048-token cap. Each model ran once per goal in B (single attempt) and C (up to eight attempts including repair). A solved cell required both gate acceptance and success on the separate scoring cases. [Frozen public inputs and settings](phase-20d-harder-public-plan.json) · [Per-cell results, model responses and usage](phase-20d-harder-public-results.json)

| Area and goals | GPT-4.1 B | GPT-5.5 B | GPT-4.1 C | GPT-5.5 C |
| --- | --- | --- | --- | --- |
| Arithmetic — distance outside an interval, round signed integers to the nearest five | 0/2 | 2/2 | 0/2 | 2/2 |
| Ownership — consume two UTF-8 strings, decode a little-endian buffer header | 0/2 | 2/2 | 0/2 | 2/2 |
| Structured programs — score a nested record, apply a flag-selected transform twice | 0/2 | 2/2 | 0/2 | 1 solved, 1 transport failure |

GPT-5.5 passed all six single-attempt cells and five repair-enabled cells on their first call. Its remaining dispatch for the flag-selected transform failed in transport and returned no usage or scorable body. GPT-4.1 returned a complete proposal on all 18 calls. Its six initial single-attempt failures included a wrong example result, two vocabulary violations and three stack or type errors. In each repair-enabled cell it repeated the rejected body on its second call, triggering the repeated-request stop. All 23 completed cells replayed exactly offline.

The little-endian task illustrates the ownership check. Given bytes 1 and 2, the expected value is 513. GPT-5.5 borrowed the buffer separately for each byte read and released the owner with `nip` after combining the bytes. GPT-4.1's body tried a read with an owned `Buffer` where `b@` requires `&Buffer`; the checker rejected it before any numeric test ran.

The flag-selected task illustrates a limit of behavioral scoring. GPT-5.5 returned `if rise rise else fall fall then` in B. It computed the expected results by calling the selected word directly twice, bypassing the requested execution-token technique. Under an additional manual requirement to use an execution token, GPT-5.5 met both behavior and technique on five of the six single-attempt controls. The published behavioral scores retain the frozen rule.

| Model | Dispatches | Reported input / output tokens | Reasoning tokens in output | Estimated fee on reported usage |
| --- | ---: | ---: | ---: | ---: |
| GPT-4.1 | 18 | 6,721 / 257 | 0 | $0.015498 |
| GPT-5.5 | 12 | 4,041 / 3,200 | 2,918 | $0.116205 |

This comparison added **$0.131703** in estimated fees and a **$0.146440** reserve for the unreported call. Cumulative estimated fees are **$0.163554**. Reservations for the two calls without usage total **$0.232880**, leaving **$4.603566** under the shared $5 ceiling. These six assistant-authored public goals describe the behavior of the tested profiles on a small workload. They are excluded from formal scoring.

### Both snapshots at 2,048 output tokens

GPT-4.1 solved 0/6 single-attempt controls and 0/6 with repair at the higher cap, matching its scores at 48 tokens. The six goals, scorer, request messages, temperature zero and standard service tier were held fixed. Offline preflight reproduced the earlier initial request digests when the cap was set back to 48. GPT-5.5 results below come from the preceding harder-control trial with low reasoning effort. [Frozen GPT-4.1 rerun](phase-20d-harder-gpt41-2048-plan.json) · [Rerun outcomes, usage and ledger](phase-20d-harder-gpt41-2048-results.json)

| Snapshot | Single attempt | Repair enabled | Reported input / output tokens | Estimated fee from reported usage |
| --- | --- | --- | ---: | ---: |
| GPT-4.1 | 0/6 | 0/6 | 6,720 / 266 | $0.015568 |
| GPT-5.5 | 6/6 | 5 solved, 1 transport failure | 4,041 / 3,200 | $0.116205 |

All 18 GPT-4.1 responses finished normally and the longest used 29 output tokens. The checker rejected a buffer read without a borrow and a nested-record operation expecting an integer. Each repair-enabled run repeated its rejected body on the second call. Ten of the 12 runs produced exactly the same sequence of bodies as at 48 tokens. All 12 rerun outcomes replayed exactly offline.

On this public set the higher output allowance did not improve GPT-4.1's behavioral score. GPT-5.5's single-attempt dispatch answer still bypasses the requested execution-token technique, as detailed above. The GPT-4.1 rerun added **$0.015568** in estimated charges. Cumulative reported usage amounts to **$0.179122**, with **$0.232880** held for earlier calls of unknown cost and **$4.587998** available.

### Rerun of the interrupted GPT-5.5 dispatch case

The public `apply-twice` repair case completed with the original snapshot, request digest, low reasoning effort and 2,048-token cap. Correctness scored **0/1** and execution-token use scored **0/1**. Both the initial proposal and the repair returned `if rise else fall then dup >r execute r> execute`. Each branch calls its transformation immediately, leaving an integer. Saving a copy leaves `execute` with an integer where it needs a token. Both attempts failed static checking at body byte 30. The repeated request stopped the search before any body reached the oracle. Offline replay reproduced the two rejections.

Adding a quote before each word name yields the frozen known solution, `if ' rise else ' fall then dup >r execute r> execute`. We verified that control separately against the gate and oracle. The earlier single-attempt direct-branch solution passed the behavioral tests and failed the technique requirement. This rerun supplies a separate observation for the repair condition and preserves the original transport failure in the earlier record. [Frozen rubric](phase-20d-gpt55-dispatch-rerun-plan.json) · [Both proposals, scores and ledger](phase-20d-gpt55-dispatch-rerun-results.json)

The two responses used 662 input and 1,030 output tokens, including 988 reasoning tokens. Their estimated cost was **$0.034210**. Cumulative estimated charges are **$0.213332**. The prior **$0.232880** reserve leaves **$4.553788** available.

The formal comparison remains at 0/480 pending independently human-reviewed oracles, the remaining registration inputs and the authorized freeze. Phase 20E stays on hold. The [offline exercise](../learning/model-profiles.md#142--which-experiment-owns-the-answer) reproduces the public selection and scoring controls without spending.

### Laptop confirmation of the six single-attempt controls

The laptop authenticated to OpenAI and sent six requests to the dated GPT-5.5 snapshot. All six initial request digests matched the published harder-control run. Each returned body passed the local checker and separate oracle on its first attempt, and all six saved observations replayed exactly offline. The dispatch body again called `rise` or `fall` directly twice, giving **6/6 behavioral and 5/6 technique-aware**. This run covered condition B only. [Settings, bodies, usage and replay evidence](phase-20d-gpt55-laptop-results.json)

The six calls took 40.5 seconds in total and used 2,179 input tokens and 2,174 output tokens, including 2,027 reasoning tokens. At the frozen public-plan rates the estimated fee is **$0.076115**. Cumulative estimated fees are **$0.289447**, with **$0.232880** reserved for earlier unknown usage and **$4.477673** available under the $5 ceiling.
