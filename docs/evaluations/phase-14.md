# Phase 14 · Can a small model write knotforth?

**Qwen3-0.6B solved 3 of 48 tasks on its first attempt.** All three were diagnoses of valid programs. None of the 24 initial code responses passed every behavioral check. With one checker message, one repair succeeded. This is weak evidence of error correction on a narrow example. The run gives no evidence of reliable independent programming in knotforth.

## Results by skill

Each entry counts correct answers out of 12. Review received the original answer alone. The checker arm started separately from that same answer with the definition diagnostic or acceptance message.

| Skill | First | Review | Checker |
| --- | ---: | ---: | ---: |
| Predict the stack | 0/12 | 0/12 | — |
| Diagnose a submission | 3/12 | 3/12 | — |
| Repair a word | 0/12 | 0/12 | 1/12 |
| Write a word | 0/12 | 0/12 | 0/12 |

There were 48 first answers, 48 independent reviews and 24 checker-assisted attempts. First and review each scored 3/48 (6.25%). Checker feedback was restricted to the 24 code tasks because executing a trace or diagnosis could give away the answer. Compare the assisted code score of 1/24 with 0/24 for each other code condition.

### Checking versus behavior

Here “accepted” means that the knotforth frontend accepted a definition in the Wasm interpreter. No native compilation was required. Correctness also required the requested signature and every independent probe, including extra caller values and exact text where specified.

| Code tasks | First | Review | Checker |
| --- | ---: | ---: | ---: |
| Repairs accepted | 1/12 | 1/12 | 2/12 |
| New words accepted | 2/12 | 2/12 | 2/12 |
| Total accepted | 3/24 | 3/24 | 4/24 |
| Total correct | 0/24 | 0/24 | 1/24 |

All three first answers accepted by the checker left an incorrect stack on at least one probe. Of the 21 remaining responses, 14 received other type, effect or lookup diagnostics, four received syntax diagnostics, two attempted to copy an owner and one conflicted with a live loan. These are first observed failures. A rejected word may also contain a logic error.

### What changed on the retry?

One attempted repair duplicated an owned string with `dup`. The unaided review retained that operation. The checker reported the ownership violation and suggested `clone`. The assisted answer used `clone` and passed all three private probes. The checker supplied a specific remedy. This success shows the model acting on that hint. It does not establish that the model inferred ownership rules on its own.

The other 23 code tasks failed in both retry conditions. No correct answer regressed. In 22 of the 24 pairs, the review and checker responses were byte-for-byte identical. Across all 48 tasks, 44 reviews repeated the first response exactly.

### Where the model struggled

* **Tracing.** Ten first answers parsed as integer stacks with incorrect values or depth. Two failed the exact response format. Show the full stack after each token, especially the prefix untouched by a word.
* **Diagnosis.** The model returned `ok` eight times and correctly identified all three valid programs. It missed all nine errors, including both copy and both loan failures. Always predicting `ok` would have earned the same 3/12. Teach how to identify the first illegal operation with the return stack visible.
* **Code.** Reinforce the difference between a valid effect and a correct result. In the public exercise W25, equal inputs hide reversed subtraction. In R1, returning zero can pass the empty-string case. [Lessons 59–62](../learning/phase-14.md) walk through both counterexamples and a borrowed image.

## Scope and limitations

The trial used knotforth v0.12.0 at `f5e5979` and a quantized Qwen3-0.6B Q4_K_M on CPU. The model received a short reference in a fixed system message. It received no worked trial solutions, private tests or prior conversations. All 48 items were hand-authored. Three draft cases were revised for overlap with normalized public examples before freezing. The public scorer controls remained separate. Prior training exposure to related Forth code is unknown.

All 120 responses were retained. None were missing or excluded. Three writing responses in each condition reached the 128-token cap. Truncated responses were scored as returned. The test covers a small selection of arithmetic, branches, stacks, text and ownership. It does not establish performance for other models, prompt formats, quantizations, larger output budgets or the full language. One item changes a skill score by 8.3 percentage points. A fair follow-up would freeze a separate set before trying a stronger model or a longer prompt.

## Reproduce

Read the [protocol](../tech-direction/model-evaluation.md) and [aggregate JSON](phase-14.json). [Public controls](../../tests/evaluation/README.md) need no model. The private replay verified the same prompts, first failed probes and complete tally from saved completions. An independent count checked the 120 arm and task pairs, denominators and result hashes. Each of 24 reference definitions passed two or three probes, 69 altogether. The [advance](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-006.md) records the evidence and review questions.

Raw prompts, completions, keys and item-level results remain in the private trial archive. Public files include only aggregate results and digests. To reproduce the aggregate from that archive follow the protocol's replay command. Keep the private set out of training material and future model prompts.
