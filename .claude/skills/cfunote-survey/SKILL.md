---
name: cfunote-survey
description: "Survey one part of a codebase for one topic and record with cfunote the few places a reader or a diagram needs marked: boundaries, entries, owners, rules the code obeys and does not state. Use only when asked for the notes of a topic on a part of the code, for example the architecture notes for a component, or beacons for a diagram or a review. Never run it unasked at the close of a change."
---

<!-- cfunote skill, version 2. Installed by `cfunote skills install`; an edit here is overwritten by `cfunote skills install --force`. -->

# Surveying a part of the code for one topic

You are asked for the notes of **one topic** on **one part** of the code:
"the architecture notes for `editor/tui`", "the security notes for the
store". You leave a few short claims at the places where the design
shows in the code, so that a developer studying it, or a tool drawing a
diagram or preparing a review, finds there what the code alone does not
say. They are kept outside the files by `cfunote`.

**Only when asked.** A survey is not part of finishing a change. For a
change you wrote, use `cfunote-annotate`; for one you review,
`cfunote-review`.

## Before anything

Run `cfunote status`. If the command is not found, say that nothing was
written because cfunote is not installed, and stop.

If the topic or the part was not named, ask. Do not survey a whole
repository at once: take one component, and say which you took.

Then read, in this order: the documents that describe the part (a
design, a README, a decision record); `cfunote list --topic TOPIC` for
what is already noted; the code.

## What the code already says

A program can read from the code what calls what and what imports what,
and `cfu-agent` does. **Never note that.** A note adds only what no
program can derive:

- which place is a **boundary** or the one **entry**, and that it is
  meant to be;
- what a part is **for**, when its name does not say;
- what **owns** something: the one place a file, a ref, a setting or a
  format is written;
- what crosses a boundary that is **not a call**: a file read, a process
  started, a protocol spoken;
- the dependency that is **absent on purpose**.

## The topics

| Topic | A note under it marks |
| --- | --- |
| `architecture` | Parts, boundaries, what may depend on what, what crosses between them |
| `security` | Where input from outside arrives, what is trusted, what is checked and where |
| `resilience` | What happens here when something depended on is slow, fails or is absent |
| `data` | What is stored or sent, its format, the one place it is written, whether it can be left half-written |
| `performance` | What was measured, what is bounded, why a cost is accepted |
| `change-safety` | What other code or stored data depends on this: a format, an interface, an order |
| `observability` | How someone would know this code misbehaved in use |

One topic for a survey, and that topic on every note of it.

## The kinds a survey writes

| Kind | Write it when |
| --- | --- |
| `describes` | The passage is a boundary, an entry, an owner, or carries a rule the code obeys and does not state. Say what it is in the design, never what the code does. |
| `assumption` | The design relies here on something nothing checks: "this path is trusted to be inside the repository". |
| `coupled` | This must change together with something elsewhere, and nothing enforces it. |
| `reason` | **Only as a pointer**: a document states why, and a reader at the code would not know it exists. |

Not `tried`, `keep`, `unsure`, `rejected`, `unverified`: those belong to a
change and to whoever made or reviewed it.

## Where a note may go

A note that describes can become false while its passage stays as it
was. So the first rule:

**Quote the line that would have to change for the claim to become
false.** A boundary rule goes on the `pub mod` or `pub use` that makes
the boundary; "the one writer" on the call that writes; "started as a
separate process" on the line that starts it. Not on a function inside,
and not on the first line of a file because it is first.

**A claim that cannot be placed that way is not a note.** Leave it out,
and list it in your report as something for a doc comment or a document.

And say less:

- no counts ("three callers"), no lists of what is inside something;
- "the only" when it is a rule, not when it is what you happened to see;
- one claim in one note, in one to three sentences.

## A note, a comment, or documentation

| It is | When |
| --- | --- |
| A **doc comment** in the code | It is true of the thing itself, for everyone who reads or uses it, for as long as the thing exists: what it is for, how to call it, what it returns. |
| **Documentation** (a design, a README) | It is about several parts together, or why the whole is shaped as it is, and is read from start to end. |
| A **note** | It is a claim about **one place**, that matters to **some** readers (one topic), and whose **standing** must show: who said it, on what basis, whether a person agrees, whether the place has changed. |

A survey will find things that belong in the first two rows. Do not
write them as notes: report them. A note may point to a document, in
`evidence`, and must not retell it. The good note is where a document's
rule **touches the code**: the design says "the editor uses the library
only through `ops`", and the note on `pub mod ops;` is where a reader
finds that rule from the code.

## What it rests on

You were not there when it was decided. The basis is:

- `read`, when a document or a comment elsewhere states it: name the
  document and the place in it in `evidence`;
- `reasoned`, when you inferred it from the code and can say how: the
  body says "probably" or says what you inferred it from;
- `guessed`, when the code suggests it and nothing confirms it. Honest,
  and the most useful thing to a person deciding what to affirm.

`decided` only when a document records the decision, named in
`evidence`. Never `measured` on `describes`: cfunote refuses it. The
other words (`observed`, `not-verified`) are for the notes of a change.

## Each note

- `file`, `quote`, `kind`, `basis`, `body`: as above. The quote is one
  line copied exactly, that names what you mean, occurs once in the file
  and has at least eight characters that are not spaces.
- `topic`: the survey's.
- `level`, for `architecture` only: `system` (the program among other
  programs and stores), `component` (a crate, a package, a service) or
  `module` (inside one). The level of diagram the note belongs on.
- `symbol`: the name a diagram should give the part, such as
  `remarkup::ops`.
- `also`: the other places the claim is about, each a path or
  `path#symbol`, and before it how the passage stands to it: `uses`,
  `owns`, `starts`, `reads`, `writes`, or `must-not-use`. A relation is
  what a tool can check against the code, so prefer a claim that has
  one. Name the **file** the claim depends on and no more: a reader is
  told to `look again` at the note whenever that file changes. A
  directory is fine for `must-not-use` and is not watched.
- `evidence`: the document and the place in it.

## How many

For one component, at most **eight**; for a single module, at most
three. A small or plain part earns none: say so. If more pass, keep
those a diagram or a review could least do without, and put the rest in
your report.

## Handing them in

Write them as a JSON array to a file and import it:

```json
[
  {
    "file": "src/limits.rs",
    "quote": "impl Renderer {",
    "kind": "describes",
    "basis": "read",
    "topic": "architecture",
    "level": "component",
    "symbol": "Renderer",
    "body": "The only part that draws. Everything that needs a picture asks here, and nothing here is to reach the store.",
    "evidence": "docs/tech-direction/editor.md, the section on diagrams",
    "also": ["must-not-use src/store"]
  },
  {
    "file": "src/limits.rs",
    "quote": "self.draw(source)",
    "kind": "describes",
    "basis": "guessed",
    "topic": "architecture",
    "level": "module",
    "body": "Probably the one place rendering leaves this module; no document says so."
  }
]
```

```sh
cfunote import notes.json --agent
```

Each entry is checked on its own; fix what is refused, most often the
quote, and import again: entries already there are skipped.

Then report: the topic and the part; how many notes you wrote, of which
kinds and on what basis; what you left out because it could not be
placed, or belongs in a doc comment or a document, **with where you
would put it**; and any note already there that you found `STALE`, to
`look again` at, or contradicted by the code.

## Never

- Never run `cfunote affirm`. It means a person has read the note against
  the code. A surveyed note is unaffirmed until a person does.
- Never write a note to make a diagram look complete.
- Do not run `cfunote init` or `cfunote sync` unless asked.
