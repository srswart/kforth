# Phase 20D OpenAI evaluation preparation

**Disposition on 2026-12-21: hold Phase 20E.** The two dated models below were visible through authenticated, read-only OpenAI metadata requests. Preparation incurred zero completion charges. Formal observations collected: **0/480**.

| Use | Model and settings | Evidence available |
| --- | --- | --- |
| Proposed formal primary D | `gpt-4.1-2025-04-14`, temperature 0, 48 output tokens | Snapshot lookup and native model listing succeeded. |
| Separate exploratory candidate | `gpt-5.5-2026-04-23`, low reasoning effort, temperature omitted, 48 total output tokens | Snapshot lookup succeeded. Parameter support and synthesis quality still need an authorized generation experiment. |

Both profiles replayed the same public correct body and false acceptance with synthetic responses. The formal collector also replayed a 480-cell synthetic matrix with a different registered fixture ID and nondefault per-model caps. These are machinery checks. The only measured synthesis results remain the [local pilot](phase-20d.md): enumeration and both hybrids solved 24/48, each standalone model solved 0/48, five of 29 accepted bodies failed independent tests, and 336/336 local runs replayed exactly.

## Formal collection prerequisites

1. Assemble a new restricted corpus with 16 goals in each of the three strata. Obtain independently human-written oracle cases and human validation of the intended answer and a plausible mutant for each goal. Verify exclusions against both earlier private trials and the original pilot.
2. The user approved a **$5 USD total ceiling** for the Phase 20D OpenAI evaluation on 2026-12-21. Record the remaining budget in the private registration (`max_usd = 5` with $0 spent). Review the [formal profile](../../tests/synthesis/openai-profiles.json), exact snapshot, disclosure terms and current token prices before freezing. The ledger needs approved integer nanodollars per input and output token and reserves worst-case cost before each dispatch. The ceiling may stop collection early.
3. Freeze the fresh formal corpus, approval and settings using the [collector commands](../../tests/synthesis/README.md#register-a-separate-formal-comparison). Retain the new seal externally and authorize that seal only after review. Credentials stay in the runtime. A replacement primary requires separate preregistration before sampling.
4. Collect the shared A baseline and matched B–D conditions on both pinned local models and the hosted primary. Replay all 480 cells, verify the separate oracle verdicts, and apply the existing rule to primary D alone. A go requires at least 29/48 solved, at most 5% wrong among accepted bodies, complete evidence and exact replay.

## Exploratory comparison

Use the [exploratory profile](../../tests/synthesis/openai-exploratory.json) on public controls first. It is excluded from formal registration. A later paid experiment should compare both snapshots on the same public goals and record truncation, refusals, selected bodies and usage at the fixed cap. Reasoning tokens can consume that cap before a body appears. Account for any authorized exploratory calls within the same $5 total and confirm the applicable prices and data terms before sampling. A better exploratory score cannot replace the registered primary or change the 20E decision.

The [offline exercise](../learning/model-profiles.md#142--which-experiment-owns-the-answer) reproduces the selection and scoring controls.
