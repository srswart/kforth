# Technical design · The knotforth developer cockpit

**Status** — Proposed. The vertical slice is a local TUI that opens a project, inspects its vocabulary, and reviews one candidate word against the saved version. The [feature brief](../developer-cockpit-feature-brief.md) gives the developer-facing walkthrough and comprehension criteria.

## Build on the existing language tools

| Existing capability | What the cockpit needs to add |
| --- | --- |
| The project loader resolves the caller and pinned dependencies. The REPL owns a checked dictionary, stack, and session state. [Project loader](../../src/packages/project.rs) · [REPL contract](repl-contract.md) | Open an explicit project and assemble a word index that retains source identity, module, visibility, origin and definition span. Show built-ins and dependencies on demand. |
| The language server resolves names in scope, reports checked effects and can fall back to declared signatures after an edit. [Navigation](../../src/tooling/navigation.rs) · [Language-server contract](language-server.md) | Link from a selected word to its resolved calls and build a reverse index for callers. Mark declared-only effects. For an indirect call, show the token and any observed target from a run; avoid claiming a unique static callee. |
| The interpreter debugger stops before an operation and exposes frames, stacks and storage. [Debugger contract](debug-adapter.md) | Run the selected example in isolation. Align adjacent stops with the executed instruction and retain the final outcome for the last step. Present only the changed stack entries and storage by default. |
| Explicit model generation uses a trusted profile and verifies a candidate against a declared goal. Today a successful REPL generation installs the word into that session. [Goal installation](../../src/repl/goals.rs) · [Terminal workflow](../learning/terminal-projects.md) | Expose a proposal before installation, keep its verification evidence, and compare it with an existing definition. Provide separate session and project actions. |

Use structured results from the Rust project loader, checker, verifier and interpreter. Keep interaction state and action handling in a frontend-independent layer. The terminal renderer consumes that state and sends actions such as selecting a word, running a case, stepping or saving. This also gives a headless test runner and a future GPUI renderer the same semantics. Existing terminal commands and editor protocols remain useful entry points.

## Represent one word across edits

Identify a word by its project or dependency identity, resolved module, and name. Bind source ranges and checked bodies to a revision. Display names alone are ambiguous when two modules both define `score`. For a derived word, retain its template or declaration origin when available.

| Question | State to keep |
| --- | --- |
| What does the project declare? | Source location, declared effect, author-supplied intent or goal, saved body or unresolved goal, and source revision. |
| What will run here? | Active checked revision in the current session, with its origin. A session-only definition can be callable even though reopening the project will lose it. |
| What change am I reviewing? | Proposed body, author or model profile, base revision, and a diff. A proposal can coexist with a working saved body. |
| What evidence applies? | Body and dependency revision, example inputs and starting state, runner, checker result, expected and actual outcomes, and any diagnostic. Label unrun or stale cases explicitly. |

A pending goal has a signature and no callable implementation. A failed edit to a defined word shows the diagnostic beside the draft and keeps the previous runnable revision identifiable. Keep verification results attached to the particular body and case that produced them.

## Drive the TUI from a review session

**Browse.** Keep the vocabulary list and selected word visible together when space permits. Use search, a pending-goal filter, and “calls” and “called by” navigation with a return path. On a narrow terminal, switch between list, detail and trace while preserving selection, filter and scroll position. Every action should be keyboard reachable. Use text labels for status even when color is available.

**Try an example.** Let the reader edit a sequence of calls and its expected result. Run the saved and proposed bodies against identical fresh project state. For bowling, replay the setup that rolls seven before each second-roll trial. Display interpreter results separately from any previously recorded compiled-target run. A selected build target is not evidence that an example ran on that host.

**Inspect a step.** Show the source token, the data stack with its top explicitly marked, and the next stop or final result. Expand return stack, storage writes and ownership information when relevant. Distinguish the checker’s explanation of a move or loan from values observed at runtime. A knotforth trap discards tentative effects. A word returning −2 completes normally, so the example must separately assert that a rejected roll preserved state.

**Review a proposal.** Before explicit generation, show the selected profile, intent, stack effect, permitted words, and examples that will be sent. Use the existing endpoint trust and credential handling. After generation show the exact source diff and the reason for each result. A candidate that passes structural checking can be run in the isolated example runner to expose a behavioral failure. Keep checker-rejected bodies diagnostic-only. A recorded proposal must exercise the same review path offline.

## Acceptance example for the evidence display

For generated bowling fixtures, retain the generator path, case identity, runner, input body, and the comparison actually performed. Group the two assertions for each body. Show status and reply-hash results separately. When a replay captures the returned bytes, offer an exact diff and UTF-8 text where decodable. An old result containing only a hash must remain labeled as such.

In the walkthrough, ask the reader which 400 path ran and what guards the score limit. The view should distinguish malformed JSON in knotforth from a failed stream read in the HTTP adapter, and a passing law from a demonstrated rejection of a faulty scorer. Display “no run recorded” for missing branch evidence. Future CFUNote integration can link an anchored observation with its basis and affirmation state. [Consumer observations and proposed checks](bowling-developer-feedback.md)

## Activation, saving and recovery

| Action | Proposed behavior |
| --- | --- |
| Preview | Replace the selected definition in a scratch source revision, re-resolve its callers, and check that revision. Replacing text at its declaration avoids appending a duplicate dictionary entry. Run examples in disposable interpreter instances. |
| Try in session | For a verified candidate, switch to a session built from the reviewed revision. Start with fresh execution state and make the reset visible. Preserve the project on disk. Discarding the trial reloads the saved revision. |
| Save to project | For the first slice, edit one project-owned ordinary definition in its source file. Show the exact patch, check the complete proposed project, verify that the file and dependencies still match the reviewed base, then publish the source replacement atomically. Reopen it through the normal project loader and verify the active definition. |
| Source changes, cancellation or failure | Invalidate evidence tied to the old revision and ignore late model or execution results. On a save conflict, retain the draft for comparison and require a fresh review. Report whether publication occurred if reopening fails after a successful write. |

Use the existing goal-resolution and solve-lock semantics for source-declared goals. The first slice can list those goals and report their state. Rewriting a goal declaration as an ordinary word, editing dependency packages, and saving multi-file AI patches require separate designs. The existing verifier’s evidence should identify what it actually checked—signature, ownership, examples and applicable laws—and which kinds of evidence are absent.

## Implementation sequence and acceptance

1. **Read-only vocabulary.** Index a fixture containing two modules with the same word name, a library word, a generated word and an open goal. A headless navigation test must resolve each selection to the correct declaration and report which entries are callable.
2. **Isolated comparison.** Provide a saved bowling word and a recorded faulty candidate. For the second roll after seven, require saved/proposed outcomes of −2/0 for four and 0/0 for three. Inspect the stored game state after rejection. Repeat the cases in reverse order and require identical results.
3. **Proposal review and persistence.** Exercise a structurally invalid proposal, the type-correct bowling mistake, and a corrected body. Verify preview leaves the live session and source intact, session-only activation disappears on reopen, and saving the corrected body survives reopen. Change the file externally during review and check that save preserves that edit. Simulate a delayed model reply after switching revisions.
4. **Developer walkthrough.** Run the task in the [feature brief](../developer-cockpit-feature-brief.md) with a developer unfamiliar with the fixture. Capture their predictions before revealing results. Treat independent identification of the wrong comparison and the active revision as evidence of comprehension; unit-test success alone cannot answer that question.

Prototype the terminal layout against these cases before choosing a TUI library or committing to a GPUI frontend. The same pre-step state that makes an editable example understandable can later support an optional CFU prediction. The proposal leaves CFU scheduling, storage and assessment policy for that later design.


## Guided implementation in the terminal

The planner writes an ordinary root goal into the existing caller. Its five fields produce a declaration the developer can inspect before publishing. The checked project loader validates names, vocabulary and examples together. The atomic caller writer rechecks the source, package pins and solution lock before replacing the file. Multiple independent goals can remain pending while one proposal is under review. The existing verifier determines which words a model may call, including its restrictions on goal-to-goal calls.

The live console owns one scratch REPL session cloned from the active revision. Moving between words preserves this session. Changing the active revision reconstructs it. The saved and proposed example runners each clone their own initial revision, so comparison order is immaterial. The scrollable Console pane shows the live stack and the last sixteen console submissions. Accepted AI bodies retain their origin and verification evidence in the per-word solution record. Historical records with a zero timestamp display “time unrecorded.” The console transcript and unsaved trials last for the current visit.

The [terminal replay](../../tests/cockpit_terminal.py) drives the five fields, observes the public request, replies from a loopback fixture, and exercises review, trial and publication through keyboard events. It also exercises wide and compact terminal layouts.
