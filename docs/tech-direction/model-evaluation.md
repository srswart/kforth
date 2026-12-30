# Phase 14 evaluation protocol

The trial measures a single small model using the knotforth v0.12.0 checker and interpreter. The frozen language revision is `f5e5979`. Teaching materials at `83d0c26` include 112 public exercises and the public scorer controls. The [exact model and instructions](../../tests/evaluation/protocol.json) and [scoring code](../../tests/evaluation/score.py) are fixed before evaluating private items. Keep the entire private directory outside the repository and the served playground.

## Design

Hand-author 12 new compositions per skill. Use one task per independent conversation. Include arithmetic and stack order, conditionals, text and ownership. Include valid ownership programs as well as rejected ones. Do not reuse any public exercise by substituting literals or renaming a word. Compare to the public questions and answers before freezing. A task with an invalid key or overlap must be replaced before collection begins. No model sees reference answers, private checks, other attempts on other items, or the teaching set. The system message contains a short fixed reference.

Use Qwen3-0.6B, Q4_K_M, offline on CPU with llama-cpp-python 0.3.16. Use greedy decoding, non-thinking ChatML, 2,048 tokens of context and at most 128 generated tokens. No tuning on trial responses. The only sample output used for setup was an unrelated public arithmetic smoke test.

1. Ask once for the trace, diagnostic class, repaired definition or new definition. Score exact integer stacks, a single diagnostic class or the behavior of checked code.
2. On every task allow one independent review of that first response without hints. Run it even if the first response was correct.
3. For repair and writing also start again from the **same first response** with one message from the definition checker. Supply the diagnostic, acceptance or an unavailable status. Never supply probe results. No additional correction attempts. Predictions receive no checker arm because executing the question could directly supply the answer.

This gives 48 first responses, 48 reviews and 24 checker-assisted responses. Use a fresh token context for each. Keep the whole completion and finish reason, including blanks and truncations. A missing answer counts as incorrect. Treat missing log records, broken controls, changed inputs and engine failures as invalid runs. Quarantine the whole run on a leaked key. Replace contaminated tasks and publish the withdrawal before a fresh comparison.

## Scoring and replay

A code response must supply a checked definition with the requested name and signature, leave no top-level output or extra values and pass every probe. Count checker acceptance separately. An accepted response can still violate the requested contract. Test at least two inputs, include asymmetric cases, preserve caller state and compare exact output and diagnostics. Equivalent implementations can pass. See the [public controls, budgets and limits](../../tests/evaluation/README.md).

Report counts over all scheduled tasks per skill. Keep gains and regressions from the initial response separate. Also compare paired review and checker outcomes for code. Describe at least one change after feedback without publishing private text. State any exclusions. These are descriptive results on a small designed sample. They cannot measure mastery, distinguish training exposure to Forth, or establish a causal effect across models.

```sh
# From the project root after installing the scoring requirements and building Wasm.
python tests/evaluation/trial.py freeze "$PRIVATE"
python tests/evaluation/trial.py run "$PRIVATE" --model "$GGUF"
python tests/evaluation/trial.py replay "$PRIVATE"
```

Use an owner-only directory containing `tasks.json` with the [record format](../../tests/evaluation/README.md#record-format). Generation requires `llama-cpp-python==0.3.16`. The [adapter](../../tests/evaluation/model.py) verifies the model digest. Freeze checks every reference and stores the Wasm binary and input hashes. Run writes the raw log once. Replay needs only Wasmtime. It recomputes every prompt, diagnostic, first failing probe, score and aggregate, then checks the saved files byte for byte. A third party can run the public controls independently. Only someone with the private records can reproduce individual trial scores.
