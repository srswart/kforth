# Practice answer key for kforth v0.3 and v0.4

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

## Phase 6A · v0.4

| ID | Answer | Check |
| --- | --- | --- |
| T3 | `[ 5, 6, 5, 6, 8, 5 ]` | The copied pair moves below 7 and 8. Removing 7 leaves five values before the count. |
| T4 | `[ 9, 2, 3 ]` | `depth` sees two values and then three. Each `nip` removes the argument below its count. |
| D3 | The checker rejects `2drop` because the top owner still has the loan from `&`. | `sample & 2drop` succeeds. The reference is released first. |
| D4 | The second name duplicates the first after ASCII case folding. | In a fresh session, `see Scale-It` still reports an unknown word after the failed submission. |
| R3 | `sample 7 tuck` | Expect `[ 7, Image(256×256, RGBA8), 7 ]`. `over` would copy an owner. |
| R4 | `: size-of ( String -- i32 ) ( a byte count ) & len nip ;` | `"π" string SIZE-OF` returns 2. `"" string size-of` returns 0. |
| W3 | `: pick-mid ( i32 i32 i32 -- i32 ) drop nip ;` | `2 5 9 pick-mid` → 5. `41 -8 0 6 pick-mid` → `[ 41, 0 ]`. |
| W4 | `: adjust! ( Image -- Image ) & width drop &mut invert ;` | `sample adjust! & 0 0 red nip` → 0. `sample grayscale adjust! & 0 0 red nip` → 178. Inspect the definition for the shared read and absence of cloning. |

For W3, `nip drop` returns the first argument and passes a test with three equal numbers. For W4, a word that only inverts also passes the pixel checks. Inspect the required sequence as well as the result.

## A future small-model trial

1. Freeze the language revision, model version, decoding settings and allowed reference material. Start each prompt with a clean context. For a first attempt, supply just the language version and the prompt. Score an attempt with compiler feedback separately.
2. Report prediction, diagnosis, repair and writing separately. For code, record syntax and type acceptance, then behavior on multiple inputs. A valid signature alone earns no behavioral pass. Keep the response and first failing input so a human can explain the mistake.
3. Treat this public set as practice. For an independent evaluation, create new tasks after freezing the teaching materials. Hold back whole compositions of words, their tests and answers from the model. Changing a literal in a worked solution provides weak evidence of transfer.
4. For example, a learner who has seen individual stack shuffles and shared reads can be asked to combine them on an unfamiliar resource. Require the caller's extra stack value to survive. Keep that specific program and expected stack private until the run is complete.
