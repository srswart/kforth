# Phase 14A · Model size and worked examples

This comparison uses new tasks to test two teaching prompts at each of two model sizes. The language, [initial scoring rules](model-evaluation.md), [reference](../../tests/evaluation/protocol.json), [model adapter](../../tests/evaluation/model.py) and interpreter binary stay fixed. The earlier tasks are reserved for replay. Do not pool the two trials.

## Locked design

Use the [comparison runner](../../tests/evaluation/compare.py) at `d6f5292`. Score eight fresh hand-written tasks in each of trace, diagnose, repair and write. For every task use one independent first answer in each of four conditions. No attempt receives an earlier answer, compiler output, hidden probe or key. This gives 128 completions. There is no weight update or fine-tuning.

| Checkpoint | Reference prompt | Lesson prompt |
| --- | --- | --- |
| Qwen3-0.6B | Phase 14 system message | Same message plus 11 worked examples |
| Qwen3-1.7B | Phase 14 system message | Same message plus the same 11 examples |

The reference already contains a short glossary and one definition. The [extra material](../../tests/evaluation/primer.json) shows stack traces, all six diagnosis labels, one repair and code examples. knotforth checks each example before a run. Only the system message grows. This measures the combined effect of those examples, their presentation and the extra context. It cannot isolate which example matters or how much extra text alone helps.

Both are Unsloth Q4_K_M GGUF checkpoints using non-thinking ChatML, greedy decoding, repeat penalty 1, seed 14, CPU with four threads and llama-cpp-python 0.3.16. Context is 2,048 tokens with at most 128 generated. The [settings](../../tests/evaluation/comparison.json) pin the larger checkpoint and the original protocol pins the smaller one. A public setup check asked both loaded models about `1 3 +`. No private task was used to choose examples or settings.

## Before and after collection

1. Keep one owner-only working directory outside Git and the web root. Check for duplicate prompts and compare normalized source and reference bodies against Phase 14, the public corpus and worked examples. Reject pure renamings or literal changes. Manually inspect the intent of close matches. Verify all keys, require different probe inputs and check that each broken program fails.
2. Freeze file digests and the rendered conditions and questions before collection. Use one clean context per answer. Count empty and truncated responses as returned. Never resample a weak response. Discard an incomplete run or any contaminated set. Unexpected engine faults invalidate the comparison.
3. Score full stack, exact text and diagnostics using the original oracle. Report all 32 tasks and each skill separately. Report checker acceptance for the 16 definition tasks independently of behavioral correctness.
4. For each checkpoint compare reference to lesson. For each prompt compare small to large. A gain is a previously incorrect item now correct. A loss is a previously correct item now incorrect. Preserve both-correct and neither-correct counts. The net difference must equal gains minus losses.
5. Publish aggregate counts. Keep raw questions, answers, probes, per-item scores and binary private. Recompute the full tally with [offline replay](../../tests/evaluation/README.md#phase-14a-matched-comparison) and check digests before interpreting it.

This is descriptive. One item changes a skill rate by 12.5 percentage points. Checkpoints can differ in training as well as parameter count. Avoid causal claims about size or learning and avoid generalizing to other languages or models.
