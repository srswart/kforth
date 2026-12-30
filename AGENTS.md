# Working on knotforth

Look up phase objectives and their order in the [knotforth roadmap](docs/roadmap.md).
Use the [ARRIVE rules](arrive/agent-rules/core.md) and [implementation plan](arrive/implementation-plan.yaml) for advances.

## Teach as we implement

knotforth is also a course in language implementation. Follow the [learning guide](docs/learning/README.md) throughout each advance, feature or fix.

- At planning time, identify a concept to learn and a mistake a learner might make. During implementation, keep the smallest revealing example, a counterexample and the actual command or test that distinguishes them. Capture decisions, failed attempts and surprises while the evidence is fresh.
- On substantive updates, refresh the advance's entire **Check for Understanding** section. Aim for 4–6 concrete questions per substantial advance. Ask for a stack prediction, a walk through the implementation, a diagnosis or repair, and a transfer to a new case. Tie questions to changed paths. Check existing CFUNote question links after reordering.
- For each new language concept, add a short teaching note, a worked trace and a runnable exercise with a separate answer and evidence under `docs/learning/`. Explain what the compiler knows, what happens at runtime and how this differs from familiar Forth where relevant. Label proposed syntax separately.
- When observable language behavior changes, extend the versioned [practice prompts](docs/learning/practice.jsonl) and [checks](docs/learning/checks.md). Exercise both a correct solution and a plausible wrong one. Keep public examples separate from future held-out evaluation.
- At handoff, link the lesson and report the questions, verified exercises and CFUNotes added. Keep general explanations in tracked teaching material, including when a source annotation would be redundant.

## CFUNote

- Before editing, run `cfunote status` and inspect notes for the affected files with `cfunote list <file>`. If the command is missing, use the [bundled Linux setup](docs/development.md#cfunote). If the notes ref is absent, consult the historical evidence linked there.
- When finishing **each advance, feature or fix**, read and apply [cfunote-annotate](.claude/skills/cfunote-annotate/SKILL.md). Actively look for qualifying observations at each design decision and experiment. Record only context a reader could not recover from the code, tests or change record. Use the full advance ID, an exact unique line and an honest basis. Keep ARRIVE's Check for Understanding questions separate. Use `serves` to connect a note to a specific question when useful. Save the reviewed import JSON under `arrive/evidence/` so a fresh checkout can study it.
- Import qualifying notes with `cfunote import <file.json> --agent`. Check for refusals, verify the anchors with `cfunote list <file>` and rerun `cfunote status`. Report the count and kinds, or why none qualified. If the tool is unavailable, disclose that and continue the work.
- For reviews of another author's changes use [cfunote-review](.claude/skills/cfunote-review/SKILL.md). Use [cfunote-survey](.claude/skills/cfunote-survey/SKILL.md) only on request.
- Leave affirmation to a person. Never edit the notes ref directly. Run `cfunote init` or `cfunote sync` only when explicitly requested.
