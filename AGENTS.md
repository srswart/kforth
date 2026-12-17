# Working on kforth

Use the [ARRIVE rules](arrive/agent-rules/core.md) and [implementation plan](arrive/implementation-plan.yaml) for advances.

## CFUNote

- Before editing, run `cfunote status` and inspect notes for the affected files with `cfunote list <file>`. If the command is missing, use the [bundled Linux setup](docs/development.md#cfunote). If the notes ref is absent, consult the historical evidence linked there.
- When finishing **each advance, feature or fix**, read and apply [cfunote-annotate](.claude/skills/cfunote-annotate/SKILL.md). Record only context a reader could not recover from the code, tests or change record. Use the full advance ID, an exact unique line and an honest basis. Keep ARRIVE's Check for Understanding questions separate.
- Import qualifying notes with `cfunote import <file.json> --agent`. Check for refusals, verify the anchors with `cfunote list <file>` and rerun `cfunote status`. Report the count and kinds, or why none qualified. If the tool is unavailable, disclose that and continue the work.
- For reviews of another author's changes use [cfunote-review](.claude/skills/cfunote-review/SKILL.md). Use [cfunote-survey](.claude/skills/cfunote-survey/SKILL.md) only on request.
- Leave affirmation to a person. Never edit the notes ref directly. Run `cfunote init` or `cfunote sync` only when explicitly requested.
