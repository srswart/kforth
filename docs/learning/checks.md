# Practice answer key for kforth v0.3

Try the [prompts](practice.jsonl) first. Each line is one JSON object with a stable ID, language version, skill and prompt. Use a fresh `kforth repl` for every task. Run a proposed definition before its probes. Each probe below starts from an empty stack. Use `clear` between probes to keep the definition.

## Predict and diagnose

| ID | Expected observation | Explanation |
| --- | --- | --- |
| T1 | `[ 8, 7 ]` | The prefix 8 survives. After `swap` the top is 2. Squaring it and adding 3 gives 7. |
| T2 | `[ String("é!"), 3 ]` | The exclusive borrow ends at `push`. A shared read consumes its own loan. The two characters occupy three UTF-8 bytes. |
| D1 | Checker error at `red`. No image is allocated. | The stack contains `Image &Image i32`. The word needs `&Image i32 i32` on top. One coordinate is missing. A valid example is `sample & 2 0 red`. |
| D2 | Runtime bounds error. A subsequent `& 0 0 red` returns 255 above the image. | The legal x range is 0 through 255. Failure discards the tentative inversion. A valid control with x=255 commits the inversion and leaves 0 at the upper left. |

## Repair and write

These are example solutions. Accept other implementations with the same contract and required edit constraints.

| ID | Example response | Probes and expected results |
| --- | --- | --- |
| R1 | `: bytes ( String -- i32 ) & len swap drop ;` | `"" string bytes` → 0, `"λx" string bytes` → 3. Both leave just one integer. |
| R2 | `sample clone &mut invert` | Expect two owners. Then `& 0 0 red` leaves 0 above them. Next `drop drop & 0 0 red` leaves 255 above the original. |
| W1 | `: affine ( i32 i32 -- i32 ) swap 3 * + ;` | `2 7 affine` → 13, `-4 1 affine` → −11, `2147483647 1 affine` → 2147483646. |
| W2 | `: lower_red ( Image -- i32 ) & 0 200 red swap drop ;` | `sample lower_red` → 0, `sample grayscale lower_red` → 29, `sample &mut invert lower_red` → 255. |

For definitions, also run `kforth check` on the submitted source alone. For successful terminal cases, check the complete stack, diagnostics on stderr and the process status. For an intended rejection, require the right stage, reason and surviving state. Try changing the operand order in W1 or the coordinate order in W2 and verify that at least one test fails.

## A future small-model trial

1. Freeze the language revision, model version, decoding settings and allowed reference material. Start each prompt with a clean context. For a first attempt, supply just the language version and the prompt. Score an attempt with compiler feedback separately.
2. Report prediction, diagnosis, repair and writing separately. For code, record syntax and type acceptance, then behavior on multiple inputs. A valid signature alone earns no behavioral pass. Keep the response and first failing input so a human can explain the mistake.
3. Treat this public set as practice. For an independent evaluation, create new tasks after freezing the teaching materials. Hold back whole compositions of words, their tests and answers from the model. Changing a literal in a worked solution provides weak evidence of transfer.
4. For example, a learner who has seen individual stack shuffles and shared reads can be asked to combine them on an unfamiliar resource. Require the caller's extra stack value to survive. Keep that specific program and expected stack private until the run is complete.
