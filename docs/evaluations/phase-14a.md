# Phase 14A · Do worked examples help?

**Both Qwen3 models went from 1/32 to 3/32 correct with the lesson.** The larger model solved more coding tasks under each prompt, but the two models tied overall. The best coding result was 2/16. On this sample, adding the lesson helped a little. Neither model wrote knotforth reliably.

## Results

Each model answered the same 32 new questions once per condition. The reference included a short knotforth glossary and one definition. The lesson condition added eleven worked examples. No answer received a retry or checker feedback.

| Measure | 0.6B reference | 0.6B lesson | 1.7B reference | 1.7B lesson |
| --- | ---: | ---: | ---: | ---: |
| Trace | 0/8 | 0/8 | 0/8 | 0/8 |
| Diagnose | 1/8 | 2/8 | 0/8 | 1/8 |
| Repair | 0/8 | 0/8 | 1/8 | 0/8 |
| Write | 0/8 | 1/8 | 0/8 | 2/8 |
| All correct | 1/32 | 3/32 | 1/32 | 3/32 |
| Definitions accepted | 4/16 | 3/16 | 5/16 | 3/16 |
| Code fully correct | 0/16 | 1/16 | 1/16 | 2/16 |
| Hit token limit | 1/32 | 0/32 | 0/32 | 0/32 |

The code denominator combines eight repairs and eight writing tasks. Acceptance measures whether a definition passed checking. Full credit required the requested contract and correct behavior on all three probes. Every fully correct definition is also included in the accepted count. All 128 answers were retained. One completion reached the 128-token cap and was scored as returned. There were no missing responses or exclusions.

## Which tasks changed?

A gain means the second condition solved a task missed by the first. A loss means the reverse. The four middle columns in each row account for all 32 tasks.

| Change | Gained | Lost | Both correct | Both missed | Net |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lesson at 0.6B | 2 | 0 | 1 | 29 | 2 |
| Lesson at 1.7B | 3 | 1 | 0 | 28 | 2 |
| Larger, reference | 1 | 1 | 0 | 30 | 0 |
| Larger, lesson | 1 | 1 | 2 | 28 | 0 |

**Teaching.** The smaller model gained one diagnosis and one writing task. The larger model gained one diagnosis and two writing tasks, while losing its one successful repair. Its three correct answers with the lesson were all different from the one it originally solved.

**Model size.** With the lesson, both models solved the same writing task and identified the same valid submission. Moving to the larger model gained a second writing task and lost a diagnosis. On the reference alone they solved different tasks. Equal totals conceal those differences.

## What the failures tell us

* **Stack tracing.** No response earned credit. The larger model returned an object containing a `stack` field on two reference traces and all eight lesson traces. The frozen rule required an integer array. A separate inspection after scoring found that all ten enclosed arrays also had incorrect values or depth. Accepting that wrapper alone would recover zero points.
* **Diagnosis.** Each condition included two valid submissions and six faulty ones. Every correct diagnosis identified a valid submission. With the lesson the small model answered `ok` on all eight. Neither model correctly identified a rejected copy or a loan conflict under either prompt.
* **Programming.** After the lesson, both models produced fewer accepted definitions while increasing the number that passed all probes. Among the three accepted definitions from the larger model with the lesson, two passed every probe. The third left an incorrect stack. A checker-only ranking would have favored its reference condition.

## What to teach next

Practice tracking the entire stack, including the caller's untouched prefix. Have learners identify the first invalid operation and show how a live loan changes the diagnosis. Use examples where two checked programs emit different text or return different integers. [Lessons 63–66](../learning/phase-14a.md) demonstrate these checks on public inputs.

A useful follow-up would compare a fixed prompt with a version that requests intermediate stack states and a separate final array. Freeze new tasks, keep the final-array scoring rule, and count intermediate errors separately. This would test whether showing the steps helps the model keep track of values.

## Limits

The 128 completions cover 32 paired tasks. One answer changes a skill score by 12.5 percentage points. This is a descriptive comparison of two quantized checkpoints. The same family and decoding settings reduce variation, but training may differ between checkpoints. The longer prompt changes both content and length. No weights were updated, and the result says nothing about lasting learning. The [Phase 14 trial](phase-14.md) used different items and retry conditions, so its scores are separate.

## Replay and evidence

The [fixed protocol](../tech-direction/model-comparison.md) and [machine-readable totals](phase-14a.json) identify the conditions and hashes. Qwen3-0.6B and Qwen3-1.7B used Q4_K_M on CPU with the same non-thinking ChatML adapter. The controlled input change was the [worked lesson](../../tests/evaluation/primer.json).

Before the freeze, comparison with public material and earlier private answers caught a repeated computation under renamed inputs and several partial overlaps. The draft items were revised. The final 16 code references passed 48 independent probes, and the supplied broken definitions all failed. The harness reproduced the exact item-level records and totals from the four saved logs. A separate count using sets of solved task IDs verified the gains, losses and denominators by skill. Public [runner instructions](../../tests/evaluation/README.md#phase-14a-matched-comparison) describe validation and replay. Individual prompts, probes, completions and scores remain private.
