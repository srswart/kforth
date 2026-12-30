# Review a bowling word in the terminal

Open a disposable copy of the one-rack [project](cockpit-bowling/main.kf) from the checkout. The cockpit uses the caller and pinned packages named by the project. Normal project checks still require a solution for every goal. The cockpit can run a separately checked dictionary of independent definitions while a goal is pending.

```sh
work=$(mktemp -d)
cp -R docs/learning/cockpit-bowling "$work/game"
kforth cockpit --project "$work/game"
```

## Arrange and scroll the cockpit

The bottom status bar identifies the active revision, the focused panel and its visible row range. Text and borders follow your terminal’s foreground and background. The status bar and selected word use reverse video. A ▸ in a panel title marks keyboard focus. Click a panel or press **F6** to move focus while browsing.

| To … | Mouse | Keyboard |
| --- | --- | --- |
| Scroll a panel | Roll the wheel over its contents. The other panels keep their places. | **PgUp / PgDn** page the focused panel. In browse mode **↑ / ↓** select a word in Words or scroll one line in Inspector and Console. |
| Inspect a word | Click its row in Words. | Select it in Words. **Enter** focuses Inspector. |
| Resize two neighbors | Drag their vertical divider left or right. | **Alt+Left / Right** moves the left divider from Words or Inspector. Focus Console to move its divider. |

Widths follow the current terminal proportions during this visit. At 72–99 columns Words shares the screen with Inspector or Console. Below 72 columns the focused panel fills the workspace. **:** opens the console prompt, where **↑** recalls the previous command and **PgUp / PgDn** still scroll. Press **Esc** to return to browsing.

**Try it.** In a wide terminal, press Tab twice to include the bundled vocabulary. Select a word. Wheel down over Words, then down over Inspector. Predict which word remains selected. Now click a different visible word. Drag the divider to give its source more room. Compare the scroll positions with the [worked observation](cockpit-answers.md#scroll-a-word-list-during-review).

## Plan and implement your first word

Press **n**. The planner takes over the workspace. **Tab** or **Enter** advances one field. **Shift-Tab** returns to the previous field with your text intact. **Esc** cancels an unsaved plan. Try building `twice` in the disposable project.

| Field | Try this | What it means |
| --- | --- | --- |
| Word name | `twice` | The name you will call from the console. |
| Stack effect | Press **↓** for `i32 -- i32`. | Read it as “consume one integer, leave one integer.” In `3 twice`, the word takes 3 from the top of the stack and puts 6 back. Use **↑/↓** for other shapes, or type your own. |
| Intent | Double the input, including zero. | Tell the model how the word should behave. |
| Allowed words | `dup +` | Optional. These are the words the body may call. Here `dup` copies a number and `+` adds two. Leave blank to use the checker’s default vocabulary. |
| Examples | `3 -> 6 \| 0 -> 0` | The values before the arrow are inputs. The values after it are the expected stack. The vertical bar starts a second case. |
| Model profile | Click a row or use **↑/↓** to choose a project profile and see its model ID, or leave **Plan only** selected. | The selection determines where a later generation request will go. Planning works offline. |

Look at the live preview on **Examples**. The first case becomes `T{ 3 twice -> 6 }T`. The braces enclose an assertion. Its left side pushes 3 and calls your word. Its right side requires exactly one result, 6. Use full `T{ … }T` assertions when an example needs setup words or other types. Try changing 6 to 9, move back and forward, and check the preview. Restore 6 before saving.

At **Save planned word?**, inspect the declaration. **Enter** writes the pending goal into the project. If you chose a model, the cockpit opens **Review model request**. The top of the screen shows the selected profile. Click **Change model** or press **Tab** to open the list, even after scrolling the request. Select a row and press **Enter** to return to the preview. **Enter** on the preview sends the request. To leave the goal pending, press **Esc** back to the list and **Esc** again to browse. **g** on a pending word opens the picker directly. During generation **d** cancels the request.

The bowling exercise starts with zero profiles. Press **F2** while browsing or choosing a model. Select a detected model with ↑/↓ or a click, then press Enter. Accept or edit its model ID and give the profile a short name. Review the settings and type **yes** to save. Enter returns to the picker with the new profile selected. **Esc** closes setup and keeps your word plan. For the same choices in a shell, use `kforth model setup`. [Set up a model and check its key](terminal-projects.md#set-up-project-models).

Once the proposal arrives, inspect the body, model ID, request time and verification counts. Then try the word:

1. Press **e**. The planner has filled in `3 twice => [ 6 ]` from the first short example. **Enter** compares it on fresh saved and proposed stacks. The saved word is still pending. The proposed `dup +` produces 6. Use **e**, **Ctrl-U** and `3 twice => [ 9 ]` to see the same output fail a different expectation. Try a new input such as −2.
2. Press **a** to activate a passing proposal. Press **:** to enter the live console. Submit `5`, then `twice`, then `dup`. Predict the stack after each Enter. Submit `0 /` and inspect the stack after the error. Use `swap`, `drop`, or `clear` to change it. **↑** recalls the previous command. The side pane shows the top item first, while a printed stack shows the top item on the right.
3. Press **Esc** to browse. Run an isolated example with **e**, then return to **:** and enter `.s`. Which stack persisted? A wide terminal displays the console alongside the word inspector. At smaller widths **:** opens the console in the detail pane.
4. Press **Esc**, then **s** and Enter to save a reviewed body. A generated goal's implementation goes into `kforth.solve.lock`. Reopen with **r** and inspect the word to see its recorded origin, body and time. **d** discards an unsaved proposal. Saving, activating, reopening, and adding a plan start a fresh working stack. Within the console, `reset` restores the active project dictionary and initial storage, including after a scratch definition.

The [worked trace](cockpit-answers.md#plan-and-try-twice) covers the stack error and isolates the two execution modes. The [terminal replay](../../tests/cockpit_terminal.py) exercises the full path with a recorded response on loopback.

## Predict, run, inspect

1. Type `/roll` and press Enter. Inspect `roll ( i32 -- i32 )`. Press `c` to follow a direct call, or `b` for callers. Backspace returns to the list. Clear the search with `/`, Ctrl-U and Enter. Tab cycles project words, pending goals and the full vocabulary. Module-qualified names distinguish words that share a spelling.
2. Search for `roll` again. Press `p`, paste the replacement below and press Enter. It accepts any individual roll from zero through ten. Predict what happens after a seven, including the value of the variable `down`.
3. Press `e`, enter `4 after-seven down @ => [ -2, 7 ]` and press Enter. Press `]` to step forward or `[` to step back. Each stop precedes the displayed instruction. The top of each stack is at the right. The last result includes the input expression’s final stack. PgDn scrolls long bodies and diagnostics.
4. Press `e`, Ctrl-U, then try `3 after-seven down @ => [ 0, 10 ]`. Repeat the four-pin case. Each run starts with an empty stack and the initial project storage. The proposal is attached to the word until you discard or save it.
5. Press `d` to discard. Preview a corrected body using `standing` in place of `10`. Try it with `a`; the header shows the active session revision. To verify persistence with a visible edit, prefix the corrected body with `0 +`, then use `s` and Enter. Reopen with `r`. To leave the source untouched, discard instead.
6. Clear the search and use Tab to inspect the pending goal. Press `g` to choose a profile. Press Enter to inspect the public goal fields and Enter again to send. The result is a proposal. You can browse while waiting and discard with `d`. Saving a generated goal publishes its checked solution lock. The walkthrough and automated checks run without a provider.

**Replacement body for step 2**

```forth
dup 0< over 10 > or if drop -2 else down @ + down ! 0 then
```

The checker verifies the input and result types on each branch. A return of −2 completes normally. An assertion must observe the stored pin count to tell whether a rejected roll changed the game. The proposed body can run in an isolated example even when a project assertion fails. Activation and saving require a checked revision and passing executable project tests. The test count and any excluded pending goals appear in the evidence. Each save rechecks the source revision, package pins and solution lock before publication.

## Write a request as text

```forth
use: Bytes
: request ( -- Buffer ) r#"{"rolls":[7,4]}"# string from-text ;
```

The literal pushes immutable text. `string` creates an owner. Inside `from-text`, `&` leaves that owner below a read loan. `utf8-bytes` ends the loan and returns a new buffer. `nip` discards the String, leaving the independent Buffer. The compiler knows the types and tracks the loan. The byte count and value at a given offset are runtime facts. Both string spellings are single-line. Backslashes are literal in both. The raw form terminates at the first double quote immediately followed by a hash.

The cursor carries its owned Buffer and a byte offset together. From `"é" string from-text 0 Cursor`, successive `read-next` calls return bytes 195, 169 and −1. Unpack each `ReadResult` with `ReadResult.*` to recover the next cursor under the byte. At end of input the offset remains 2. A negative offset is outside the cursor’s valid domain. This prototype keeps the one-result word signature and uses ordinary records.

For a returned Buffer, try `request => utf8 {"rolls":[7,3]}` in an example on a project containing the word. The cockpit compares every byte. A failure shows the first differing offset, expected and actual octets and a bounded preview. Non-UTF-8 results have a binary preview. The portable test equivalent consumes two buffers with `Bytes::first-difference`.

**Exercise.** Predict the mismatch offset above and the value of the actual byte. Predict both second-roll outcomes before running them. Explain why formatting −2147483648 by taking its positive absolute value fails. Then run the [fixture](../../examples/ranges.kf) and compare with the [answers and execution evidence](cockpit-answers.md).
