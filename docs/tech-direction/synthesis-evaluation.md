# When should a host rely on a solved word?

**Phase 20D decision protocol.** The [local pilot](../evaluations/phase-20d.md) exercises the machinery. The formal comparison still needs fresh independent human oracles and the hosted condition. Host integration is on hold. Freeze the decision rule, models, evidence policy and workload before generating answers. [Design](specifications-and-synthesis.md#20d--model-requests-and-evaluation) · [Advances](../roadmap.md#phase-20d) · [Phase 14A baseline](../evaluations/phase-14a.md)

## Three audiences for examples

| Material | Proposer | Acceptance gate | Independent scorer |
| --- | --- | --- | --- |
| Shown examples, public contracts and laws | Yes | Yes | Yes |
| Fixed withheld third of examples | No | Yes | Yes |
| Human-authored oracle examples and laws | No | No | Yes, after selection |

Freeze 48 new synthetic goals, 16 each for arithmetic and flags, ownership of strings and buffers, and structured programs using records, branches and typed tokens. Keep the last two groups executable through integer observations. The generator need only supply integers and records of integers. Include boundary, malformed-body and wrong-but-well-typed controls outside the scored set. A person must independently validate each oracle against a known answer and a plausible mutant. Reject overlaps with public exercises, the primer, previous trials, replay samples or training data. Keep held-out task text, logs and answers access controlled.

The [OpenAI preparation record](../evaluations/phase-20d-openai-preparation.md) identifies the formal snapshot, the separate exploratory candidate and the approvals still outstanding.

## Matched runs

| Condition | Initial search | Repair |
| --- | --- | --- |
| A | Deterministic enumeration through six words | None |
| B | Model alone | One attempt total |
| C | Model alone | Up to eight attempts total |
| D | Same enumeration as A, then model if needed | Up to eight model attempts total |

Freeze enumeration order and work caps, case and split seeds, prompt bytes, generation parameters, endpoint versions, cost ceilings, retry rules and the preselected primary model. Include Qwen3-0.6B, Qwen3-1.7B and one named large hosted model. Condition A is a shared baseline. Run B–D separately for each model. With one run per cell this is 480 goal runs. Never choose the best model after observing results. Disable cross-condition cache reuse. Score one selected body per goal. Mark no answer, exhaustion, refusal, unsupported host and infrastructure failure separately. Keep every proposed body in the restricted evidence log, including rejected ones.

Run the normal gate before opening the oracle. A passing final body that fails the oracle is a false accept even if a different attempt would have passed. Record every stage outcome and the first failure. Record transport and prompt identifiers, model and date, source and tool versions, attempt order, budgets, seeds and timing environment. Redact keys and private source from shared evidence. Replay proposals and recompute the gate, selection, oracle verdicts and counts offline. Compare with the frozen run, treating missing or inconsistent evidence as indeterminate. Preserve original timings and token counts separately from replay timings.

## Decision sheet

- **Primary risk** is false accepts divided by accepted final bodies, reported with both counts. Zero accepted gives an undefined rate and cannot justify proceeding. An unscorable acceptance makes the decision incomplete.
- **Solved** means accepted and oracle-correct divided by 48, including unsolved goals in the denominator. Report by condition, model and group. Publish attempts to acceptance, number of candidates and tokens, proposer time and gate time per goal. Separate compile and execution time where possible.
- Measure in-process gate latency per candidate with warmup, hardware, toolchain, target, sample counts, stage reached, median and tail percentiles. Report full traversals separately from early exits. Under 10 ms is an experimental target. [Phase 16 build times](../evaluations/phase-16-performance.md) measure a different workload.
- Proposed go rule for **one preregistered D condition** is at least 60% solved (29 of 48) and at most 5% false accepts among accepted bodies. Require complete data and exact offline replay. Freeze or amend these provisional thresholds before freezing tasks. A go permits 20E design and implementation. Otherwise record a hold, identify failures and explicitly defer 20E or plan a new preregistered comparison. A completed evaluation need not be a successful result.

For a scoring control, 29 correct and one wrong among 30 accepted gives 29/48 solved and 1/30 false accepts. Two wrong among 31 with 29 correct fails the risk limit. Dividing two by 48 would reverse the decision. Each solved task moves the total by about 2.08 percentage points. Report counts and uncertainty. Conclusions apply to this task set and recorded providers only. Hosted responses can drift.

## Handoff

Publish the decision, limitations, digests and replay instructions alongside the existing evaluation reports. Keep task, oracle, response, repair and lock material out of Phase 21 training. Pass on the protocol and aggregate failure categories. Devices require an independent trust review even after a go. A signed answer authenticates its origin and context. Sampling still leaves residual risk.
