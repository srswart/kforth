---
name: cfunote-review
description: "Review a finished change you did not write and record with cfunote what a careful reviewer sees: what is not verified, what the code relies on without checking, what must change together. Use when asked to review-annotate, annotate a finished advance or someone else's change, or to leave reviewer notes for a later reader."
---

<!-- cfunote skill, version 2. Installed by `cfunote skills install`; an edit here is overwritten by `cfunote skills install --force`. -->

# Annotating a change you did not write

You are reading a finished change as a reviewer and leaving up to five
short claims about passages of it for the developer who will study it
later. They are kept outside the files by `cfunote` and shown beside the
code, each marked when the code under it changes.

You did not write this code. You cannot know what was tried or guessed
unless it is written down. What you can add is what a careful reviewer
adds.

## Before anything

Run `cfunote status`. If the command is not found, say that annotations
were not written because cfunote is not installed, and stop there.

Read, in this order: what the change was for (its advance, ticket or
description); its commit messages; the diff; then the code as it stands,
and any document the description points to.

## The test

For each thing you might note: *could a competent developer recover this
from the diff, the code around it, the tests and the change's own
description?* If yes, do not write it.

**Most changes earn few.** Writing none is a correct result; say so.

## What you may write

| Kind | Write it when |
| --- | --- |
| `unverified` | The code handles a case no test runs and nothing records as tried. Say what is not covered. |
| `assumption` | The code relies on something it does not check. Say what, and what would make it false. |
| `coupled` | This must change together with something elsewhere, and nothing enforces it. Name the other place. |
| `reason`, `rejected` | **Only as a pointer**: a report, a decision record or the description already states it, and a reader at the code would not know that document exists. One sentence, and `evidence` naming the document and the place in it. Do not retell the document. |

A note may carry a `topic` when it is for one lens (the list is in
`cfunote status --json`, under `vocabulary`): an `assumption` about what
is trusted is `security`; an `unverified` case of a dependency failing is
`resilience`. One topic, or none.

## What you may not write from your own knowledge

`tried`, `keep`, `unsure`: only the writer of the code knows what was
tried, what looks removable and is not, and what was a guess. Write one
only if the writer recorded it somewhere, and then as a pointer with
`evidence`.

`describes` (what a passage is in the design) is the writer's to write, or
a survey's (`cfunote-survey`), not a review's. Write one only as a
pointer: a design document states the boundary or the rule, a reader at
the code would not know, and `evidence` names the document.

Do not infer a reason and present it as known. If you infer, the basis is
`reasoned` and the body says "probably". A note you cannot ground is not
written.

## What is never a note

- What the code does; a restatement of the task; anything already in a
  comment beside the passage.
- Advice, a to-do, a request, or anything addressed to whoever reads it.
- **A defect.** If you find that the code is wrong in a case, that is a
  bug: report it, with how you know. Do not write it as a note. Once it
  is reported, an `unverified` or `assumption` note may say what the code
  relies on and point to the report.

## A note, a comment, or documentation

| It is | When |
| --- | --- |
| A **doc comment** in the code | It is true of the thing itself, for everyone who reads or uses it, for as long as the thing exists: what it is for, how to call it, what it returns. |
| **Documentation** (a design, a README) | It is about several parts together, or why the whole is shaped as it is, and is read from start to end. |
| A **note** | It is a claim about **one place**, that matters to **some** readers (one topic, or someone following a change), and whose **standing** must show: who said it, on what basis, whether a person agrees, whether the place has changed. |

A note may point to a document, in `evidence`, and must not retell it.
If what you have would be a good first line of a doc comment, write the
comment and no note.

## Notes already there

Run `cfunote list` on the files of the change. Do not repeat a note that
is there. Report, and do not fix:

- a note marked `STALE`, or `look again` (a file it is tied to has
  changed since it was written), that the change made so;
- a `describes` note that repeats a comment beside it, that a count or a
  list will make false, or that is quoted where its claim cannot break.

## Checking a claim

You may run the code to check a claim, on a copy. What you saw is then
`observed`, and `evidence` says what you ran. A figure someone else
measured and you read is `read`. A claim that is part read and part
inferred is `reasoned`, and the body says which part is which.

## Each note

- `file`: the path, relative to the repository's root.
- `quote`: one line copied exactly from the file that **names what you
  mean**: a definition, a call, a constant with its value. Never a line
  that could stand anywhere. It must occur exactly once in the file and
  be at least eight characters that are not spaces.
- `kind`: one you may write.
- `basis`: exactly one word: `measured`, `observed`, `read`, `reasoned`,
  `decided`, `guessed`, `not-verified`.
- `body`: one to four plain sentences. The claim, then what it rests on.
- `topic`, `evidence`, `also`, `advance`, `serves`: as they apply.

At most **five** for one change, and at most **two** on one function, or
on one screenful where there are no functions. Tests and scripts may be
annotated like any other code.

## Handing them in

Write them as a JSON array to a file and import it:

```sh
cfunote import notes.json --agent
```

Each entry is checked on its own; fix what is refused, most often the
quote, and import again: entries already there are skipped.

Then report: how many notes you wrote and of which kinds; how many
candidates you dropped and the commonest reason; what you found among
the notes already there; **any defect you found, separately and first**.

## Never

- Never run `cfunote affirm`. It means a person has read the note against
  the code.
- Do not run `cfunote init` or `cfunote sync` unless asked.
