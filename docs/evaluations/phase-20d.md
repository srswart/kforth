# Phase 20D · Do model proposals improve on local search?

**Hold Phase 20E.** On 48 synthetic problems, enumeration solved 24. Neither local model solved an additional problem. More importantly, five of the 29 bodies that knotforth accepted failed separate tests. A successful check tells us what the supplied evidence covers. It cannot replace an independent test of intent.

The formal decision is **indeterminate**. The primary hosted condition has no observations and the pilot tests were assistant-authored. This pilot tests the machinery and identifies failure modes. It provides no measurement of OpenAI performance.

[Decision rule](../tech-direction/synthesis-evaluation.md) · [Frozen settings](../../tests/synthesis/protocol.json) · [Redacted measurements](phase-20d.json) · [Run the controls](../../tests/synthesis/README.md) · [Lessons 135–139](../learning/phase-20d.md)

## Results

A is shared enumeration. B is one model call per problem. C allows up to eight calls with repair. D tries A first and invokes C only on exhaustion. The model stops on the first acceptance, an unusable reply or a repeated request. Every row uses the same 48 problems. The last three columns give correct answers out of 16 in each group.

| Search | Accepted | Solved | Wrong among accepted | Arithmetic | Ownership | Structure |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 29 | 24 | 5/29 | 9 | 5 | 10 |
| Qwen3-0.6B B | 0 | 0 | undefined | 0 | 0 | 0 |
| Qwen3-0.6B C | 0 | 0 | undefined | 0 | 0 | 0 |
| Qwen3-0.6B D | 29 | 24 | 5/29 | 9 | 5 | 10 |
| Qwen3-1.7B B | 0 | 0 | undefined | 0 | 0 | 0 |
| Qwen3-1.7B C | 0 | 0 | undefined | 0 | 0 | 0 |
| Qwen3-1.7B D | 29 | 24 | 5/29 | 9 | 5 | 10 |

The threshold is at least 29/48 solved and at most 5% wrong among accepted bodies in the preregistered primary D run, with complete evidence and exact replay. Both local D runs missed both thresholds at **50% solved and 17.2% wrong among accepted**. Illustrative 95% Wilson intervals are 36.4–63.6% and 7.6–34.5% respectively. The tasks share patterns and come from one author. These intervals illustrate sensitivity to small counts. They do not estimate performance on arbitrary programs.

### What happened to the other goals?

- Enumeration accepted 12 arithmetic, seven ownership and ten structure bodies. Three arithmetic and two ownership bodies failed separate tests. **Fallback cannot repair these five** because acceptance ends the search before a model sees them. Both D runs chose exactly the same winners as A.
- Of 11,467 enumerated bodies, 7,155 failed checking, 4,250 failed shown examples and 33 failed withheld examples. The remaining 29 completed the gate. Enumeration ran out of options on 19 problems.
- Every 0.6B call hit the 48-token limit. The adapter discarded incomplete answers. This budget left no usable body to repair. For 1.7B, B produced one truncated answer and 47 rejected bodies. Of those, 33 failed body shape, 13 failed checking and one failed a shown example. In C the counts were one truncation and 98 rejections (65, 32 and one respectively). D exhausted repairs on all 19 remaining problems.
- The hosted B, C and D conditions account for 144 **unrun** cells. These are excluded from the 336 observed cells. No credential was available. The pilot allowed no hosted traffic or spend. Local stub tests exercise the two HTTP formats separately from these trials. A separate simulated matrix tested all 480 positions, the spending limits and the decision path. Its synthetic replies contribute no measurements here.

## Cost and timing

301 local calls consumed 81,469 input and 7,764 output tokens. There were 34,585 candidate checks and zero provider fees. Model time below is per inference call. Full gate time covers all stages per accepted candidate, before independent scoring. A dash indicates no observations. Times are median and 95th percentile in milliseconds.

| Search | Calls | Input / output tokens | Model ms | Candidates | Full gate ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| A | 0 | 0 / 0 | — | 11,467 | 0.199 / 0.543 |
| 0.6B B | 48 | 12,694 / 2,304 | 2,425 / 18,073 | 0 | — |
| 0.6B C | 48 | 12,694 / 2,304 | 2,128 / 6,792 | 0 | — |
| 0.6B D | 19 | 5,060 / 912 | 2,227 / 3,523 | 11,467 | 0.170 / 0.724 |
| 1.7B B | 48 | 12,694 / 607 | 2,680 / 4,007 | 47 | — |
| 1.7B C | 99 | 27,486 / 1,196 | 1,842 / 3,685 | 98 | — |
| 1.7B D | 39 | 10,841 / 441 | 1,550 / 2,803 | 11,506 | 0.164 / 0.634 |

The 11,438 early exits in A took 0.00356 / 0.01052 ms. Full passes (29 per A or D row) were below the experimental 10 ms target at p95. The [JSON report](phase-20d.json) preserves per-stage distributions, group outcomes and anonymous goal counts, attempts, tokens and timings. Measurements use in-process checks after a public warmup. Compilation and execution within the gate were timed together. Some collection overlapped other builds. Treat these timings as exploratory. Search time excludes helper startup and model loading.

The Linux x86-64 container had a four-CPU quota on an AMD EPYC 9V74 host. The release helper used rustc 1.100.1 and wasmi 0.46. Local Q4_K_M weights used llama-cpp-python 0.3.16, four threads, greedy decoding, a 2,048-token context and seed 42. Each condition loaded a fresh model. Matching prefixes could be reused within one condition. The 48-token completion limit is specific to this experiment.

## What replay proves

The pilot freeze at `d27acb1` on 2026-12-21 at 02:54 UTC pinned the helper, settings, source, exclusions, corpus and weights. Its SHA-256 seal is `996ed3282b0aa5db2d981a82e0ed06c4d9ea33425ca173679cbd53548416290b`. The helper digest is `94fa3c0390da594a9e572d523ee84df69aff2a32c7dc095e363861deb944444c`. The [manifest](phase-20d.json) records the remaining digests and the original environment.

Each task had three examples. Seed 42 exposed two and withheld one from the proposer. Separate oracle cases stayed out of both the prompt and the gate. Before sampling, all 48 oracles accepted the intended implementation and rejected a plausible faulty one. A later control exposed missed matches across escaped JSON newlines. Rechecking all 48 problems against the five original exclusion digests with decoded strings found no matches. Normalized text checks against practice, primer, controls and two earlier trials cannot establish semantic novelty or rule out pretraining overlap.

**336/336 replays matched** with both the frozen and updated builds. Replay reconstructed prompts and attempt order, checked every candidate, selected the winner again and applied the separate tests to that winner. Original timings were kept out of semantic equality. A second tally checked winners, counts and the public export against restricted logs. Replaying stored proposals makes no fresh model calls.

Run the [public controls](../../tests/synthesis/README.md) without any credentials. They cover a false acceptance, missing attempts, changed split or order, a leaked canary and the decision boundary at 1/30 versus 2/31 wrong. To reproduce the private counts, an authorized reviewer needs the sealed files and the published seal. The report command verifies replay before export. Keep task text, answers, locks, repairs and raw responses restricted through review and exclude them from future scoring and Phase 21 training.

## Remaining work before a formal decision

1. Prepare fresh goals with human-written independent oracle cases. A person must validate each intended answer and mutant. The synthetic pilot cannot be promoted by adding a key.
2. Approve data handling and spend, review the [hosted collection path](../../tests/synthesis/README.md#register-a-separate-formal-comparison) and freeze a new comparison before sampling. The original primary was `gpt-4.1-2025-04-14` in D. If unavailable, register a replacement before collecting anything. The [native command](../development.md#try-a-model-proposal) supports individual opt-in requests independently.
3. Rerun all matched conditions on the same new set, replay the evidence and apply the rule to the preregistered primary. Until then, keep host integration deferred.
