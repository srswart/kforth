# Feature brief · The knotforth developer cockpit

**Available locally.** In the terminal cockpit a developer can plan a word, generate a proposal with a selected profile, compare the body against examples, and try it at a persistent project prompt. The [guided walkthrough](learning/cockpit.md#plan-and-implement-your-first-word) goes from an empty plan to a saved implementation. [Technical design](tech-direction/developer-cockpit-tech-design.md)

## The developer’s question

“I asked an AI to change how scoring works. Which word did it change? Why does the new version accept this roll? What will my teammate get when they open the project?”

A knotforth application grows by giving small operations names, then using those words to define larger ones. Its vocabulary is a natural way into an unfamiliar project. The cockpit should let a developer start at a domain word such as `roll`, see its purpose and stack effect, follow its callers or ingredients, and run an example without losing their place. This serves the person learning a codebase as much as the author reviewing a model’s work.

## What it feels like to use

On opening a project, show its own words first, grouped by source module. A standalone caller gets its own group. Keep library words and built-ins searchable and available when the reader follows a call. Selecting a word reveals its signature, one sentence of intent when supplied, its source, and an editable example. If the author has supplied no intent, say so. A stack effect describes values consumed and produced; it cannot tell the reader what counts as a legal bowling roll.

An illustrative screen during a review:

```text
Bowling score service                     Example runner: interpreter

Project words              roll  ( i32 -- i32 )
  Scoring                  Record one roll and return its status.
    reset       defined
  > roll        defined    Saved body          main.kf
    score       defined    Proposed change     local model · unsaved
    complete?   pending
                           After rolling 7, try rolling [4]
                           Expected     −2   more pins than standing
                           Saved        −2   rejected
                           Proposed      0   accepted

                           Compare bodies   Step through   Edit example
```

Here, `roll` is callable throughout the review. A proposed replacement is attached to it. By contrast, `complete?` has a declared goal and still needs a callable body. The developer should be able to answer both “what can I call now?” and “what still needs doing?” from this screen.

## First review session

1. Select `roll` and read what it promises. Inspect the exact proposed body beside the saved body. The proposal checks each roll against ten pins but overlooks pins already knocked down.
2. Start a fresh game, roll seven, then try four. Both bodies return an integer of the declared type. Only the saved body returns the required rejection code, −2. A negative status is an ordinary return value here, so also inspect what happened to game state.
3. Change the second roll to three and replay from the same start. Both versions should accept the spare. Step through the four-pin case to find the comparison that allowed it. The developer can now explain the mistake in the language of the application.
4. Reject the faulty proposal. Try a corrected one in the session, inspect its effect on callers, then explicitly save it. Close and reopen the project to see which definition survived.

The fixture is a proposed review exercise based on the bowling service’s scoring contract. It can use a recorded model response, so everyone can reproduce the same mistake.

## What can the developer actually conclude?

Selecting the bowling service’s `handle` should reveal a readable request, expected reply and observed comparison. Its 58 generated assertions describe 29 bodies. A developer following a reply-hash mismatch should be able to find the original fixture and see which bytes were compared when those bytes were captured. Likewise, someone selecting the score-bound law should see whether it has ever rejected a known bad scorer. These are concrete examples of what “passed” needs to communicate. [Bowling session evidence](tech-direction/bowling-developer-feedback.md)

## What the first milestone must demonstrate

| Ask the developer to… | Evidence to collect |
| --- | --- |
| Find a callable word and a pending goal, then explain the difference. | Which entries they choose and whether they can identify the active body without prompting. |
| Decide whether to accept the first proposal. | Their prediction for both second rolls, the example they run, and the specific rule or instruction they identify. |
| Say what the AI changed and what was checked. | Whether they can locate the body diff and distinguish a passing type check from a failing behavioral example. |
| Try, discard, save and reopen. | Their prediction before reopening and the definition actually loaded afterward. |

Observe a developer completing this session before investing in a graphical frontend. Record where they lose their place, need coaching, or confuse a model’s claim with an observed result. Use those observations to decide whether the next improvement belongs in navigation, execution feedback, or proposal review.

A later GPUI frontend could make dense traces and side-by-side comparisons easier to read. Later Check for Understanding (CFU) prompts could invite a prediction immediately before a revealing step. The first milestone provides that moment through editable examples and stepping; formal questions, scoring, and learning records are future work.
