---
name: cfunote-annotate
description: "Annotate code you have just written with cfunote: at the close of a change, record what a later reader could not work out from the code (what you tried, guessed, did not verify, what looks removable and is not). Use when finishing an advance, a feature, a fix or any change you wrote, or when asked to annotate, leave notes, or record why."
---

<!-- cfunote skill, version 2. Installed by `cfunote skills install`; an edit here is overwritten by `cfunote skills install --force`. -->

# Annotating code you wrote

At the close of a change you made, leave up to five short claims about
passages of it for the developer who will study it later and was not
there. They are kept outside the files by `cfunote` and shown beside the
code, each marked when the code under it changes.

You are the only one who knows what you tried, what you guessed and what
you did not check. That is what to write down. Nobody can recover it
later, including you.

## Before anything

Run `cfunote status`. If the command is not found, say that annotations
were not written because cfunote is not installed, and carry on: this
never blocks the work.

## The test

For each thing you might note: *could a competent developer recover this
from the diff, the code around it, the tests and the change's own
description?* If yes, do not write it.

**Most changes earn none.** Writing none is a correct result; say so.

## What earns a note

Most to least valuable. The first five only you can write.

| Kind | Write it when |
| --- | --- |
| `unsure` | You chose a value, a name or an approach without a reason you would defend. Say what you guessed. |
| `unverified` | The code handles a case you did not run or could not run. Say what was not checked. |
| `tried` | Something else was tried here and failed, and the code does not show it. Say what, and how it failed. |
| `keep` | The passage looks removable, redundant or wrong, and is not. Say what breaks without it. |
| `rejected` | A real alternative was weighed and turned down. Say which and why. |
| `coupled` | This must change together with something elsewhere, and nothing enforces it. Name the other place. |
| `assumption` | The code relies on something it does not check. Say what, and what would make it false. |
| `reason` | A figure or a choice has a measurement or a decision behind it that the code does not carry. Give the figure and where it came from. |
| `describes` | The change **made or moved a boundary, an entry or the one owner of something**, and a reader of the passage could not tell. Say what the passage is in the design. See below. |

Be honest about `unsure` and `unverified`. They are the notes a reader
values most, and the ones it is most tempting to leave out.

## A note that describes

`describes` is the one kind that is not about how the change was made. It
says what a passage **is in the design**: the only way in, the one place
something is written, one side of an agreement with something outside, a
rule the code obeys and does not state ("nothing below this is used from
outside the crate"). Never what the code does, and never a tour of what
you built: at most **one** for a change, and none for most.

It goes out of date in a way other notes do not: its passage can stay as
it was while the claim stops being true. So:

- **Quote the line that would have to change for the claim to become
  false**: the `pub mod` or `pub use` that makes the boundary, the one
  call that crosses it. Not a function inside. If no such line exists,
  leave the note out.
- No counts ("three callers"), no lists of what is inside something, and
  "the only" only when it is a rule, not an observation.
- Nothing a program could read from the code: what calls what, what
  imports what.
- Its basis is `decided` (and `evidence` names the document or the
  person), `read` or `reasoned`. Never `measured`: cfunote refuses it.

## What does not

- What the code does. The code says that.
- A restatement of the task or the commit message.
- Anything already in a comment beside the passage. If it belongs in the
  code for everyone who reads the code, write a comment instead.
- Renames, moves, formatting, generated code.
- Advice, a to-do, a request, or anything addressed to whoever reads it. A
  note states something about the code; it never asks for anything.
- **A defect.** If the code is wrong in a case, fix it or report it. A
  note is not where a bug is filed.

## A note, a comment, or documentation

| It is | When |
| --- | --- |
| A **doc comment** in the code | It is true of the thing itself, for everyone who reads or uses it, for as long as the thing exists: what it is for, how to call it, what it returns. |
| **Documentation** (a design, a README) | It is about several parts together, or why the whole is shaped as it is, and is read from start to end. |
| A **note** | It is a claim about **one place**, that matters to **some** readers (one topic, or someone following a change), and whose **standing** must show: who said it, on what basis, whether a person agrees, whether the place has changed. |

A note may point to a document, in `evidence`, and must not retell it.
If what you have would be a good first line of a doc comment, write the
comment and no note.

## Each note

- `file`: the path, relative to the repository's root.
- `quote`: one line copied exactly from the file that **names what you
  mean**: a definition, a call, a constant with its value. Never a line
  that could stand anywhere (`}`, `Ok(out) => {`, `let result = x;`). It
  must occur exactly once in the file and be at least eight characters
  that are not spaces. cfunote refuses it otherwise and says why.
- `kind`: one from the table.
- `basis`: what the claim rests on. Exactly one word: `measured`,
  `observed` (you saw it happen), `read` (in code or a document),
  `reasoned`, `decided`, `guessed`, `not-verified`. Be exact: `reasoned`
  is not `measured`. Which document, or by whom, goes in `evidence`.
- `body`: one to four plain sentences. The claim, then what it rests on.
- `topic`: optional, and one only. Which lens the note is for, when it is
  for one: `architecture` (parts, boundaries, what may depend on what),
  `security` (what is trusted or checked, where outside input arrives),
  `resilience` (what happens when something depended on fails or is
  slow), `data` (what is stored or sent, its format, who owns it),
  `performance` (what was measured, what is bounded, why a cost is
  accepted), `change-safety` (what else depends on this: a format, an
  interface, an order), `observability` (how someone would know it
  misbehaved). A reviewer of that topic, or a tool, asks for those notes.
  Most `tried` and `unsure` notes have none. Do not add one to be found.
- `level`: with `topic` `architecture` only: `system`, `component` or
  `module`, the level of diagram the note belongs on.
- `evidence`: where it can be checked, if anywhere: a report and finding,
  a test's name, a commit.
- `also`: other places it is tied to: a path, or `path#symbol`. Before
  it, when it helps, how the passage stands to that place: `uses`,
  `owns`, `starts`, `reads`, `writes`, or `must-not-use` (the dependency
  that is absent on purpose). For example `"must-not-use src/store"`.
  Name the **file** the claim depends on and no more: a reader is told to
  `look again` at the note whenever that file changes.
- `advance`: the advance or ticket the change belongs to, if there is one.
- `serves`: if the change has questions for understanding and the note
  helps answer one, `{"advance": "ADV-X-001", "question": 2}`, counting
  from 1.

## How many

At most **five** for one change, and at most **two** on one function. If
more pass the test, keep the five a reader would most regret not knowing,
favouring the kinds at the top of the table. A small change gets fewer.

## Handing them in

Write them as a JSON array to a file and import it:

```json
[
  {
    "file": "src/limits.rs",
    "quote": "pub const MAX_SOURCE_BYTES: usize = 20_000;",
    "kind": "reason",
    "basis": "measured",
    "body": "20,000 is where the renderer's own limit refuses a dense flowchart after about 1.3 s. Without this limit, 71 KB kept it busy for 15 s.",
    "evidence": "docs/evaluations/ADV-EDITOR-012-editor-security.md, finding 3",
    "topic": "performance",
    "advance": "ADV-EDITOR-012"
  },
  {
    "file": "src/limits.rs",
    "quote": "pub fn render(&self, source: &str) -> Result<Picture, Failure> {",
    "kind": "describes",
    "basis": "decided",
    "topic": "architecture",
    "level": "module",
    "body": "The one entry to drawing: the limit is checked here and nowhere below, so nothing may call draw directly.",
    "evidence": "docs/tech-direction/editor.md, the section on diagrams",
    "also": ["must-not-use src/store"],
    "advance": "ADV-EDITOR-012"
  }
]
```

```sh
cfunote import notes.json --agent
```

`--agent` records that an agent wrote them. Each entry is checked on its
own; one that is refused does not stop the others, and the command exits
with status 1 if any was. Fix what was refused, most often the quote, and
import the file again: entries already there are skipped.

Then say in your report how many notes you wrote, of which kinds, and
anything you decided not to note and why.

## Never

- Never run `cfunote affirm`. It means a person has read the note against
  the code. You are not that person.
- Never edit `refs/notes/cfunote` by hand.
- Do not run `cfunote init` or `cfunote sync` unless asked: they change
  the clone's git settings and talk to the remote.
