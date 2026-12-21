# Phase 20D OpenAI evaluation preparation

**Disposition on 2026-12-21: hold Phase 20E.** The two dated models below were visible through authenticated, read-only OpenAI metadata requests. Preparation incurred zero completion charges. Formal observations collected: **0/480**.

| Use | Model and settings | Evidence available |
| --- | --- | --- |
| Proposed formal primary D | `gpt-4.1-2025-04-14`, temperature 0, 48 output tokens | Snapshot lookup and native model listing succeeded. |
| Separate exploratory candidate | `gpt-5.5-2026-04-23`, low reasoning effort, temperature omitted, 48 total output tokens | Snapshot lookup succeeded. The public comparisons below exercised 48- and 2,048-token output caps. |

Both profiles replayed the same public correct body and false acceptance with synthetic responses. The formal collector also replayed a 480-cell synthetic matrix with a different registered fixture ID and nondefault per-model caps. These are machinery checks. The only measured synthesis results remain the [local pilot](phase-20d.md): enumeration and both hybrids solved 24/48, each standalone model solved 0/48, five of 29 accepted bodies failed independent tests, and 336/336 local runs replayed exactly.

## Formal collection prerequisites

1. Assemble a new restricted corpus with 16 goals in each of the three strata. Obtain independently human-written oracle cases and human validation of the intended answer and a plausible mutant for each goal. Verify exclusions against both earlier private trials and the original pilot.
2. The user approved a **$5 USD total ceiling** for the Phase 20D OpenAI evaluation on 2026-12-21. Use the remaining budget when registering a run. After both public comparisons below, $4.881709 is available conservatively, so the current whole-dollar collector can register up to $4. Review the [formal profile](../../tests/synthesis/openai-profiles.json), exact snapshot, disclosure terms and current token prices before freezing. The ledger needs approved integer nanodollars per input and output token and reserves worst-case cost before each dispatch. The ceiling may stop collection early.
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

Estimated fees from reported usage across both comparisons now total **$0.031851**. Carrying forward **$0.086440** for the earlier HTTP 400 leaves **$4.881709** available under the single $5 ceiling.

The formal comparison remains at 0/480 pending independently human-reviewed oracles, the remaining registration inputs and the authorized freeze. Phase 20E stays on hold. The [offline exercise](../learning/model-profiles.md#142--which-experiment-owns-the-answer) reproduces the public selection and scoring controls without spending.
