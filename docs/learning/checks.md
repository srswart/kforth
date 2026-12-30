# Practice answer key for knotforth v0.3 through v0.12.0

Try the [prompts](practice.jsonl) first. Each line is one JSON object with a stable ID, language version, skill and prompt. Use a fresh `kforth repl` for portable tasks and a fresh browser playground for Phase 13. Run a proposed definition before its probes. Each probe below starts from an empty stack. Use `clear` between probes to keep the definition.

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

## Phase 6B · v0.4.1

| ID | Example answer | Check |
| --- | --- | --- |
| T5 | `[ 40, 5, 2 ]` | Remainder 2 keeps the dividend’s sign. The quotient is −3, so the difference is 5. Two values precede the count. |
| T6 | `[ 0, 42, -6 ]` | Unsigned −1 is the maximum. Signed −1 is below zero. The true mask preserves 42. The last integer is the bitwise complement of 5. |
| D5 | Runtime division by zero at `mod`. The final stack is `[ 255 ]`. | The tentative edit rolls back. Change 0 to 1 and drop the remainder before reading the pixel to get 0. |
| D6 | `sample & width 0= nip` | The original `0=` expected an integer and received `&Image`. Width consumes the loan and returns 256. The test leaves 0 and `nip` drops the owner. |
| R5 | `: half-down ( i32 -- i32 ) 2/ ;` | `-7 half-down` → −4, `8 half-down` → 4. Dividing by 2 passes the even case but returns −3 for −7. |
| R6 | `: high-byte ( i32 -- i32 ) 24 rshift ;` | `-1 high-byte` → 255, `-2147483648 high-byte` → 128, `1 high-byte` → 0. Shifting left fails all three. |
| W5 | `: percent ( i32 i32 -- i32 ) 100 swap */ ;` | `3 4 percent` → 75, `-1 3 percent` → −33, `30000000 40000000 percent` → 75. Ordinary multiplication before division overflows on the last case. |
| W6 | `: in-band ( i32 -- i32 ) dup 10 20 within and ;` | For inputs 9, 10, 19, 20 and −1 expect 0, 10, 19, 0 and 0. Check `42 19 in-band` → `[ 42, 19 ]`. An inclusive upper end fails at 20. |

## Phase 6C · v0.4.2

| ID | Answer or one possible definition | Evidence and counterexample |
| --- | --- | --- |
| T7 | `[ 77, 6 ]` | The outer flag 2 selects the nested block. Zero selects 5. Requiring exactly −1 for truth would produce 7 at the top. |
| T8 | `[ 40, 1 ]` | The first implicit false arm preserves 20. The second true arm doubles it. Running both bodies would produce 46. |
| D7 | The checker rejects different live loans at `THEN`. Try `sample 0 IF ELSE THEN & width nip`. | Both original arms borrow independently. One read after the join leaves 256. Changing only the flag still fails. |
| D8 | The selected division by zero fails at runtime. The last line leaves `[ 255 ]`. | A tentative inversion is discarded. Replace the divisor with 1 and the committed image yields 0. |
| R7 | `: cap ( i32 -- i32 ) dup 10 > IF drop 10 THEN ;` | Inputs −3, 10 and 11 give −3, 10 and 10. Without `drop` the true arm leaves an extra integer. |
| R8 | `: edit ( Image i32 -- Image ) IF &mut invert THEN ;` | `sample 0 edit & 0 0 red nip` gives 255. Change the flag to 2 for 0. Dropping the image in the false arm loses the owner. |
| W7 | `: sign-of ( i32 -- i32 ) dup 0< IF drop -1 ELSE 0= IF 0 ELSE 1 THEN THEN ;` | Inputs −2147483648, 0 and 7 give −1, 0 and 1. Omitting the minus on the negative result passes the other two probes. |
| W8 | `: excite ( String i32 -- String ) IF &mut "!" push THEN ;` | `"é" string 0 excite & len nip` gives 2. Flag −1 gives 3. `&` in place of `&mut` cannot supply exclusive access. |

## Phase 6D · v0.4.3

| ID | Answer or one possible definition | Evidence and counterexample |
| --- | --- | --- |
| T9 | `[ 7, 9, 11 ]` | One 9 is saved and one sits above 7. `depth` pushes 2. Counting the saved cell as well would give 12 on top. |
| T10 | `[ -1 ]` | The body decrements once before testing. `0<=` gives −1 and `UNTIL` consumes it. A positive pretest would skip the decrement and leave 0. |
| D9 | The checker rejects `drop` because the saved reference keeps the image borrowed. Try `sample & >R R> width nip`. | This gives 256. Replacing `drop` with `dup` still attempts to copy an owner. |
| D10 | The REPL interpreter exhausts its instruction budget. The last stack is `[ 78 ]`. | The test always succeeds and the jump back costs a step even with an empty body. Try `BEGIN 0 WHILE REPEAT` instead. The same final stack now comes with no error. |
| R9 | `: twice ( i32 -- i32 ) >R R@ R> + ;` | Inputs −3, 0 and 7 give −6, 0 and 14. The original `dup` leaves a saved cell at the end of the word. |
| R10 | `: down ( i32 -- i32 ) BEGIN dup 0> WHILE 1- REPEAT ;` | Inputs −2, 0 and 3 give −2, 0 and 0. The original body leaves an extra cell at `REPEAT`. Removing the test's `dup` instead leaves no counter for the body. |
| W9 | `: copies ( i32 i32 -- i32 ) >R 0 BEGIN R@ 0> WHILE over + R> 1- >R REPEAT R> drop nip ;` | `7 0 copies` and `7 -2 copies` give 0. `77 -3 4 copies` gives `[ 77, -12 ]`. Replacing `over +` with `1+` gives 4 on top. |
| W10 | `: bangs ( String i32 -- String ) >R BEGIN R@ 0> WHILE &mut "!" push R> 1- >R REPEAT R> drop ;` | `"é" string 3 bangs & len nip` gives 5 bytes. Counts 0 and −1 give 2. A shared `&` fails the type check at `push`. |

## Phase 6E · v0.4.4

Check the exact program bytes and the final stack separately. Quotes delimit text and `\n` stands for LF. The terminal command `.s` shows the stack after a printing line. Exclude the stack display and diagnostics when comparing output.

| ID | Answer or one possible definition | Evidence and counterexample |
| --- | --- | --- |
| T11 | `"A  -7 \n"` and `[ 19 ]` | Two spaces separate A and the minus sign. The number word adds a third space after 7. Changing the count to 1 keeps the stack and changes the bytes. |
| T12 | `"éé\n"`, five bytes and `[ 8 ]` | `spaces` drops its zero count on exit. Each é takes two bytes. Changing 233 to 65 gives three bytes for the same number of scalar values. |
| D11 | At runtime `EMIT` rejects the surrogate value. No program bytes appear and `.s` shows `[ 99 ]`. | `65 emit 233 emit` prints `"Aé"`. Replacing 55296 with 57343 still selects a surrogate. |
| D12 | The character needs two bytes. At most 8,190 spaces fit. Failure publishes zero bytes. | `8190 spaces 233 emit` uses exactly 8,192 bytes. The same count plus one space and an ASCII character fits, which can hide counting characters instead of bytes. |
| R11 | `: echo-n ( i32 -- i32 ) dup . cr ;` | `42 -7 echo-n` prints `"-7 \n"` and leaves `[ 42, -7 ]`. Zero produces `"0 \n"`. Omitting `dup` fails the return check. |
| R12 | `: gapper ( i32 -- ) 65 emit spaces 66 emit cr ;` | Counts −1, 0 and 3 give `"AB\n"`, `"AB\n"` and `"A   B\n"`. The singular word leaves the count behind. |
| W11 | `: dashes ( i32 -- ) BEGIN dup 0> WHILE 45 emit 1- REPEAT drop cr ;` | `77 3 dashes` prints `"---\n"` and leaves `[ 77 ]`. Zero and −2 both print just LF. A line feed inside the loop breaks both cases. |
| W12 | `: indent ( i32 i32 -- i32 ) spaces dup . cr ;` | `99 -4 2 indent` prints `"  -4 \n"` and leaves `[ 99, -4 ]`. `7 -1 indent` prints `"7 \n"`. Swapping the inputs first can pass an equal-input probe such as `2 2 indent`. |

## Phase 7 · v0.5.0

Use consecutive submissions for stateful probes. `clear` removes stack results while preserving named values. `reset` starts a new trial.

| ID | Answer or one possible solution | Probes and counterexamples |
| --- | --- | --- |
| T13 | `[ 3, 8 ]` and hits holds 8. | Both locations identify hits. Fetching before duplicating gives two numbers and fails at the store. |
| T14 | `[ 4, 9 ]` | The second read sees the original. A shared edit would incorrectly give 4 twice. Change the first write to index 1 and expect 4 then 0. |
| D13 | `2 buffer & >R R> drop &mut 1 7 b!` | The checker rejects `&mut` because the loan made by `&` is still on the return stack. Restoring it without dropping it leaves a reference on top. Follow the repair with `& 1 b@ nip` for 7. |
| D14 | `bytes take-buffer & 0 b@ swap bytes !` | The runtime rejects index 2. The probe reads 8. Replacing 2 with 1 in the failed submission makes the probe read 3. |
| R13 | `0 variable tally : add-to ( i32 -- ) tally @ + tally ! ;` | `7 add-to -3 add-to tally @` → 4. Without the fetch, addition receives a location. |
| R14 | `: last-byte ( Buffer -- i32 ) & len >R & R> 1- b@ nip ;` | `2 buffer &mut 1 42 b! last-byte` → 42. A one-byte zeroed buffer gives 0. Omitting `1-` indexes past the end. An empty buffer fails at −1. |
| W13 | `0 variable high : record ( i32 -- i32 ) high @ max dup high ! ;` | `77 -5 record 9 record 2 record` → 77, 0, 9, 9. Without storing the maximum the last result would be 2. |
| W14 | `2 buffer: pair : put-first ( i32 -- i32 ) >R pair take-buffer &mut 0 R> b! & 0 b@ swap pair ! ;` | Set index 1 to 7. Inputs 0 and 255 return themselves. A separate 256 fails and the bytes remain 255 and 7. Reversing the write and read indices can hide an unwanted change to byte 1. |

## Phase 8 · v0.6.0

Check generated values with direct calls before testing a selector. Restart the session for each exercise.

| ID | Answer or one possible solution | Probes and counterexamples |
| --- | --- | --- |
| T15 | `[ 7, 3 ]` | Capture 12 and 5. The runtime subtracts 12 then 5 from 20. Sharing the last parameter would give 10. |
| T16 | `[ 7, 5, ' dec ( i32 -- i32 ) ]` after THEN and `[ 7, 3 ]` at the end. | The return stack is empty at both points. It holds the copied token during the first call. Flag 1 gives 20 above 7. |
| D15 | `4 buffer & >R R> drop ' size execute` | The checker rejects the move at execute while the shared loan is saved. Restoring and dropping it before dispatch gives 4. |
| D16 | `[ quiet ] make lit answer` | The original fails at emit during checking. No output or new name appears. Both targets are checked for either flag. The repair captures 4. |
| R15 | `define: scale ( i32 -- i32 ) param * ; [ 8 3 - ] make scale times-five` | Inputs −2, 0 and 4 give −10, 0 and 20. Leaving out subtraction produces two staged results. |
| R16 | `: inc ( i32 -- i32 ) 1+ ; : keep ( i32 -- i32 ) ; : maybe ( i32 i32 -- i32 ) IF ' inc ELSE ' keep THEN execute ;` | `7 0 maybe` gives 7. `7 -1 maybe` gives 8. An integer cannot join a quoted word at THEN. |
| W15 | `define: stretch ( i32 -- i32 ) param * param + ; [ 2 3 * ] make stretch stretch-six 2 make stretch stretch-two` | `4 stretch-six 4 stretch-two` gives 30 and 10. Input −1 gives zero for both. Omitting the second parameter and addition gives 24 and 8 for input 4. |
| W16 | `: triple ( i32 -- i32 ) 3 * ; : half ( i32 -- i32 ) 2 / ; : select-op ( i32 i32 -- i32 ) IF ' triple ELSE ' half THEN execute ;` | `88 -7 0 select-op` gives 88 and −3. `88 5 -1 select-op` gives 88 and 15. Replacing `2 /` with `2/` would round −7 down to −4. |

## Phase 9 · v0.7.0

| ID | Answer or one possible solution | Probes and counterexamples |
| --- | --- | --- |
| T17 | `[ 7, 891568578, String("abc"), 3 ]` | Shared reads keep the owner. Replacing `swap` with `drop` loses the checksum. |
| T18 | `[ 2 ]` | The decomposed spelling gives 3. Counting visible characters would give 1 in both cases. |
| D17 | `& len nip` | The second loan at `&` conflicts with `&mut`. After rollback the next line returns 3. Reversing the loan order still conflicts. |
| D18 | `see crc32` | The first call lacks `&String`. The second word is unknown. With both repairs `"a" string & crc32 nip` gives −390611389. |
| R17 | `: digest ( String -- i32 ) & crc32 nip ;` | Use `"abc" string digest` for 891568578 and empty text for 0. The old drop kept the owner and failed the result type. |
| R18 | `"abc" string & crc32 swap & len` | Expect 891568578, the owner and 3. Without swap the top is an integer at the second borrow. |
| W17 | `: matches ( String i32 -- i32 ) swap & crc32 nip = ;` | `7 "abc" string 891568578 matches` leaves 7 and −1. Flip one bit to 891568579 for 0. Using `<>` reverses the two results. |
| W18 | `: hash-length ( String -- i32 ) & crc32 swap & len nip xor ;` | `"é" string hash-length` gives 235179324. Empty text gives 0. Using addition instead gives 235179328 on the accent. |

## Phase 10 · v0.8.0

| ID | Answer or one possible solution | Probes and counterexamples |
| --- | --- | --- |
| T19 | `[ 8, 7, 14 ]` | Staging begins at depth zero. Using the prompt depth instead would give 8 and 16 above the prefix. |
| T20 | `[ 11, 14 ]` | After swap, m=2 and b=3 for f. For g the bindings reverse. Input 1 gives 5 for both and hides the mistake. |
| D19 | `[ 3 ] constant n` | The checker reaches emit through noisy for either flag. No output or new name appears. The repair gives 3 and avoids that call. |
| D20 | `: bump ( i32 -- i32 ) bump! ; 5 bump` | The result is 7. A compiler word needs a definition to receive its instructions. Neither calling it at the prompt nor quoting it works. |
| R19 | `define: wrap captures( step code( i32 -- i32 ) ) ( i32 -- i32 ) splice step ; [ { 1- } ] make wrap prev` | `4 prev 0 prev` gives 3 and −1. The old param expects an integer slot. A quotation containing only drop fails the return check. |
| R20 | `compiler: square! ( i32 -- i32 ) postpone dup postpone * ; : area ( i32 -- i32 ) square! ;` | `-4 area 0 area` gives 16 and 0. Postponing only the first word still leaves a bare operator in the recipe. |
| W19 | `define: shift captures( a i32 b i32 ) ( i32 -- i32 ) param a * param b + ; [ 1 2 + -2 ] make shift times-three-minus-two` | `88 4 times-three-minus-two -1 times-three-minus-two` leaves 88, 10 and −5. Reversing the bindings gives 88, −5 and 5. |
| W20 | `define: chain captures( a code( i32 -- i32 ) b code( i32 -- i32 ) ) ( i32 -- i32 ) splice a splice b ; [ { 2* } { 2* 1+ } ] make chain quad-plus-one` | `3 quad-plus-one 0 quad-plus-one` gives 13 and 1. Reversed splices give 14 and 2. |

## Phase 11 · v0.9.0

| ID | Answer or one possible solution | Probes and counterexamples |
| --- | --- | --- |
| T21 | `[ 99, 9, 2, 9 ]` | The projection consumes the duplicate. Selecting left instead gives `[ 99, 2, 2, 9 ]`. |
| T22 | `[ 8, 2 ]` | A zero flag chooses nip and keeps the second input. A true flag chooses drop and keeps the first. Reversing the arms gives 2 then 8. |
| D21 | `Note.body` | An owned string cannot move through a shared loan. The rejected read leaves `[ Note("x") ]`. The direct projection gives `[ String("x") ]`. |
| D22 | `generic: keep ( T -- T ) ;` | Integer copying succeeded. String copying failed before the drop. Only `i32 -- i32` appears as checked for echo. Try `"a" string keep` above the earlier 3. |
| R21 | `& Tag.number` | After `7 "hi" string Tag` this keeps the tag below 7. Then `swap Tag.text & len nip` leaves 7 and 2. The original dup fails. |
| R22 | `generic: left ( T U -- T ) drop ;` | Try `6 "hello" string left` and `"y" string 2 left`. Expect 6 then the owned string. Repeating T rejects these calls. |
| W21 | `record: Point ( x i32 y i32 ) ; : difference ( Point -- i32 ) Point.* - ;` | `99 8 3 Point difference 3 8 Point difference` leaves 99, 5 and −5. Swapping the fields reverses both signs. |
| W22 | `generic: right ( T U -- U ) nip ;` | `"x" string 3 right 8 "hi" string right & len nip` leaves 3 and 2. Using drop instead fails the result type check. |

## Phase 12 · v0.10.0

| ID | Answer or one possible solution | Probes and counterexamples |
| --- | --- | --- |
| T23 | `[ 9, 4, 6 ]` | Reversing the imports makes no difference. Swapping the two qualified calls gives 9, 6 and 4. The bare word is ambiguous. |
| T24 | `[ 12, 7 ]` | The token already points to M::f. The later bare call selects the root word. Calling M::f explicitly a second time gives 12 and 12. |
| D23 | `' M::read execute` | The public wrapper can use its own private helper. Direct calls and quotes from the root both fail for secret. |
| D24 | `use: Base Base::n` | Imports belong to the declaring module. A::read yields 3. Until the root imports Base, it cannot name Base::n. |
| R23 | `Y::size X::size -` | The result is 4. Reversing the two qualified names gives −4. An unqualified size has two candidates. |
| R24 | `A::P.x B::P` | The original P belongs to A. Extracting the integer and constructing B::P gives `B::P(7)`. Test it with `B::P.x`. |
| W23 | `module: Steps 3 constant amount pub : advance ( i32 -- i32 ) amount + ; ;module use: Steps` | `4 advance -5 Steps::advance` leaves 7 and −2. Removing pub hides the word. Direct access to Steps::amount fails. |
| W24 | `module: Base pub : twice ( i32 -- i32 ) 2* ; ;module module: Four use: Base pub : quad ( i32 -- i32 ) twice twice ; ;module use: Four` | `5 quad -2 Four::quad` gives 20 and −8. Removing the import inside Four leaves twice unresolved. |

## Phase 12A · v0.11.0

| ID | Answer or one possible solution | Probes and counterexamples |
| --- | --- | --- |
| T25 | `[ 7, -56 ]` | Joining 9 first leaves 81 above 7. Joining the saved task adds 25. Swapping before subtraction gives 25 − 81, regardless of timing. Omitting the swap gives 56. |
| T26 | `[ String("red"), String("blue") ]` | The pending send owns blue until the first receive. Changing the first word after `send` to `join` and closing both endpoints blocks progress. |
| D25 | `"hi" string clone ' echo spawn join` | The swap left a live loan below the owner. Cloning makes two owners. Omitting the clone returns just one. |
| D26 | `3 ' adjust execute` | Following read-n reaches the private state of the session. Its fetch disqualifies adjust even though its signature matches a pure arithmetic word. |
| R25 | `1 channel 2 send >r recv drop r> join close recv swap close` | This gives 2. Closing the receiver before the first receive wakes the blocked send with an error. |
| R26 | `: maybe ( i32 i32 -- i32 ) >r ' sq spawn r> if join else join drop 0 then ;` | `4 1 maybe 4 0 maybe` gives 16 and 0. Removing the else body leaves a handle on one arm. |
| W25 | `: sq ( i32 -- i32 ) dup * ; : gap ( i32 i32 -- i32 ) ' sq spawn swap ' sq spawn join swap join - ;` | `77 3 5 gap -4 1 gap` leaves 77, −16 and 15. A final swap before subtraction reverses both signs. |
| W26 | `: relay ( String -- String ) channel close recv swap close ;` | `"é" string relay & len nip "" string relay & len nip` leaves 2 and 0. Dropping the receiver instead of closing it fails checking. |

## Phase 13 · v0.12.0

Use **Run** for setup, then submit probes in the console. Read the label, stack, storage and actual marker separately. A click supplies 1, and a tap supplies column then row. All coordinates start at zero.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T27 | Label 6, stack `[ 81, 6 ]`. | A single click yields 5 and `[ 81, 5 ]`. A leaked event would add another stack item. |
| T28 | Label 171, marker (3, 7), stack `[ ]`. | Swapping the inputs gives 79 at (7, 3). The checker accepts both. |
| D27 | `: inc ( i32 -- i32 ) 1+ ; : tick ( i32 -- ) inc ui-label text! ; ui-button ' tick on-click` | inc leaves an extra integer. The handler must consume the event. A click displays 2. |
| D28 | `99 ui-label text! 0 11 ui-canvas marker!` | Row 12 fails at runtime and leaves 4 at (4, 0). The repair commits 99 and (0, 11). |
| R27 | `: add ( i32 -- i32 ) 1+ ; 8 ' add spawn join ui-label text!` | A worker cannot write the label. The parent displays 9, or 0 for input −1. Both leave the stack empty. |
| R28 | `: draw ( i32 i32 -- ) ui-canvas marker! ; ui-canvas ' draw on-point` | Taps at (3, 7) and (7, 3) light those points in order. Fixing the control alone leaves them reversed. |
| W27 | `0 variable n : tick ( i32 -- ) n @ + 3 mod dup n ! ui-label text! ; 0 ui-label text! ui-button ' tick on-click 44` | Four clicks give 1, 2, 0, 1 on the label and in storage. The stack stays `[ 44 ]`. Modulo 4 fails on click three. |
| W28 | `: mirror ( i32 i32 -- ) swap 23 swap - dup ui-label text! swap ui-canvas marker! ; ui-canvas ' mirror on-point` | (0, 7) gives 23 at (23, 7). (23, 3) gives 0 at (0, 3). Subtracting from 24 sends the first tap out of bounds. |

## Phase 16 · Conditional Wasm

These v0.12.0 prompts use the direct compiler from [lesson 71](phase-16.md). Save each export as a separate file and build it with `kforth build file.kf --target wasm-direct`. Call the named export with the indicated arguments.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T29 | At zero the data stack holds 4 and the return stack holds 9. The result is −5. At −2 the data stack holds 9 and the return stack holds 4. The result is 5. | Equal operands conceal a missing exchange. Compare both flags with distinct values. |
| D29 | In the conditional-only build (`38d9b7f`), the direct compiler encountered unsupported `depth` while emitting both arms. `export : test ( -- i32 ) 42 ;` worked there. With lesson 72, the original also returns 42. | A zero flag prevents runtime execution. It cannot remove the unsupported instruction from the checked definition. |
| R29 | `export : ratio ( i32 -- i32 ) dup 0= IF drop 0 ELSE 12 swap / THEN ;` | Inputs 0, 3 and −2 yield 0, 4 and −6. Dividing before testing the input traps on 0. |
| W29 | `export : gate ( i32 -- i32 ) IF 10 ELSE 0 THEN ;` | Inputs −3, 0 and 1 yield 10, 0 and 10. A leading `0>` incorrectly returns 0 on the negative flag. |

## Phase 16 · Loops and depth

Use [lesson 72](phase-16.md#72--what-survives-one-more-iteration) with the v0.12.0 CLI containing direct loop support. For W30, build with `--target wasm-direct` and call the named export.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T30 | After consuming the first flag, data holds 7 and 3, with 1 saved. The second test leaves 3 and 7 with 0 saved. The result is −4. | Count 0 still swaps once, returning 4. A pre-test loop would skip the swap. |
| D30 | `[ 1 ]` and `[ 17, 2 ]`. The 42 lives on the return stack. The caller's 17 counts toward data depth and survives the call. | An implementation that counts only the current frame would return 1 for both calls. |
| R30 | `: countdown ( i32 -- i32 ) BEGIN dup 0> WHILE 1- REPEAT ;` | Inputs 3, 0 and −2 give 0, 0 and −2. The original incorrectly yields −1 and −3 on the last two. |
| W30 | `export : triangle ( i32 -- i32 ) 0 >r BEGIN dup 0> WHILE dup r> + >r 1- REPEAT drop r> ;` | Inputs −1, 0, 1, 2 and 4 yield 0, 0, 1, 3 and 10. Replacing the sum with `r> 1+ >r` returns 2 on input 2. |

## Phase 16 · Linking and tokens

Use [lesson 73](phase-16.md#73--which-word-does-execute-call) and a fresh REPL for T31 through R31. Build W31 with `--target wasm-direct`.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T31 | After the first call, data holds 41 and the return stack holds the second token for `inc`. The final result is 42. | Omitting `r>` leaves 41 where the next `execute` needs a token. |
| D31 | `inc` returns one integer. `sink` returns nothing. Use `: keep ( i32 -- i32 ) ;` and quote `keep` in the false arm. | `8 0 choose` gives 8. `8 1 choose` gives 9. Identical input types alone cannot justify a join. |
| R31 | `: apply ( i32 -- i32 ) ' plus-seven execute ;` | Inputs 5 and −7 give 12 and 0. The number 7 cannot select a word. The template produces a word that you can quote. |
| W31 | `: inc ( i32 -- i32 ) 1+ ; : dec ( i32 -- i32 ) 1- ; export : adjust ( i32 i32 -- i32 ) IF ' inc ELSE ' dec THEN execute ;` | `adjust(8,0)` gives 7. Flags 1 and −1 both yield 9. Adding `0>` before `IF` misclassifies −1. |

## Phase 16 · Publishing output

Use [lesson 74](phase-16.md#74--when-does-output-become-visible) for the REPL trace and the Node reader. Compile each export with `--target wasm-direct`.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T32 | `2d 37 20 c3 a9 0a` and `[ -7 ]`. The space after 7 counts and é takes two bytes. | Omitting `dup` prints the same text and leaves `[ ]`. |
| D32 | The scalar takes four bytes. Adding 8,189 spaces needs 8,193 bytes. Both getters return zero. | With 8,188 spaces the pointer is nonzero and the length is 8,192. An ASCII A still fits with 8,189 spaces. |
| R32 | `export : show ( i32 -- i32 ) dup . cr ;` | The original lacks its result. Inputs 65 and −2147483648 return unchanged with `"65 \n"` and `"-2147483648 \n"`. Using `emit` instead prints A for 65 and traps on the negative value. |
| W32 | `export : mark ( i32 -- i32 ) 65 emit dup . 12 swap / ;` | Expect 4 with `"A3 "`, a trap with empty text, then −6 with `"A-2 "`. Omitting `swap` divides the input by 12 and loses the zero-divisor trap. |

## Phase 16 · Storage and rollback

Use [lesson 75](phase-16.md#75--what-survives-a-failed-write) for the REPL trace and the Node host. Compile R33 and W33 with `--target wasm-direct`. Reuse the same instance for each sequence.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T33 | The first `!` fills the slot again. The last line leaves `[ 77 ]`, drops the owner and leaves the slot vacant. The next take fails. | Replace `nip` with `swap data !` to retain the bytes. A new read then returns 77 again. |
| D33 | The integer rolled back to 0. The byte leaked from the failed attempt. The correct answer is 0. | A leaked cell alone would give 100. Committing both would give 108. After a successful write with the division removed, the next read gives 108. |
| R33 | `export : read-last ( -- i32 ) data take-buffer & 1 b@ swap data ! ;` | Both calls return 0. The original drops the owner and traps on the second call. |
| W33 | `1 buffer: data export : bump ( -- i32 ) data take-buffer & 0 b@ 1+ dup >r >r &mut 0 r> b! data ! r> ;` | The first two results are 1 and 2. Call 255 returns 255. Both later calls trap because 256 exceeds the byte range. Dropping the owner instead of replacing it breaks the second call. |

## Phase 16 · Strings and loans

Use [lesson 76](phase-16.md#76--what-moves-when-a-string-grows) for the trace and Node host. Compile R34 and W34 separately with `--target wasm-direct`.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T34 | `[ 6, 2 ]`. The top owner was the clone. The new shared loans read the clone first, then the original. | `dup` on the owned value fails at check time. Changing the suffix to `"!"` gives `[ 3, 2 ]`. |
| D34 | The meter charges 32 bytes per iteration. Either half could be missing. Replace the append loop body with just the literal and `drop`, preserving the counter update. | At 131,073 iterations the literal-only loop traps if the literal is charged. Success points to the missing literal charge. In the correct build the original loop first traps at 65,537. |
| R34 | `export : extend ( -- i32 ) "é" string & drop &mut "!" push & len nip ;` | Returns 3. The original `swap` moves the loan below the owner and the checker rejects `&mut`. |
| W34 | `export : widths ( i32 -- i32 ) IF "é" ELSE "!" THEN string clone &mut "🙂" push & len nip swap & len nip 10 * + ;` | The results are 15, 26 and 26. Omitting `swap` tries to borrow an integer. Reversing the weighting gives 51 and 62. |

## Phase 16 · Records and specializations

Use [lesson 77](phase-16.md#77--how-many-stack-items-is-a-record) for the REPL trace and the Node host. Compile W35 with `--target wasm-direct`.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T35 | The data stack is `[ 11, 1 ]` and the return stack is empty. The shared projection copies the pair. `Boxed.title` consumes the record and moves out its string. | `depth` counts one record. The integer 9 plus two bytes gives 11. Replacing `é` with `🙂` gives `[ 13, 1 ]`. |
| D35 | The first coordinate arrived correctly. The extra argument field in a private global still holds 9. Check the send before `execute`. With 5 there, expect 53 and 35. | A correct build returns 73 and 37 in both cases. In a separate build skipping the result transfer, the new second field stayed zero, giving 70 and 30. |
| R35 | `: price ( Label -- i32 ) & Label.id swap Label.text & len nip + ;` | Returns 10. The shared read leaves the owner available. The original tries to duplicate a label that owns a string. |
| W35 | `record: Ticket ( n i32 name String ) ; generic: keep ( T -- T ) ; export : bill ( i32 -- i32 ) keep "café" string Ticket keep keep Ticket.* & len nip + ;` | Two concrete bodies. One for `i32` and one shared by both ticket calls. Inputs 37, −5 and 0 give 42, 0 and 5. Replacing the second ticket call with `dup drop` fails ownership checking. |

## Phase 16 · Portable bindings

Use [lesson 78](phase-16.md#78--what-crosses-the-binding-boundary) to run the trace and compare both builds. Test R36 and W36 as separate direct modules.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T36 | `[ 1149489673, 7 ]`. The payload is `C3 A9 F0 9F 99 82 21`. Each loan ends at its consumer. The string survives `crc32` until `nip` discards it after `len`. | The UTF-8 text is `é🙂!`. Omitting the push gives six bytes and a checksum of −2003498389. |
| D36 | The red channel alone cannot detect an alpha change. Check the full first pixel for `B2 B2 B2 FF`. A four-byte inversion produces `B2 B2 B2 00`. | Check the green and blue quadrants separately as well. After grayscale and inversion the expected red values are 106 and 226. |
| R36 | `export : brightness ( -- i32 ) sample grayscale &mut invert & 0 0 red nip ;` | Returns 178. The original gives the image owner to an operation requiring an exclusive loan. Integer `invert` has a different effect. |
| W36 | `export : read-gray ( i32 i32 -- i32 ) sample grayscale & 2swap red nip ;` | The two off-diagonal results are 149 and 29. Both bad coordinates trap. The final call gives 77. Swapping x and y first reverses the first two answers and leaves the last one unchanged. |

## Phase 16 · Scoped tasks

Use [lesson 79](phase-16.md#79--when-is-a-task-finished) to compare the two execution paths. Each example starts in a fresh program.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T37 | After the first join the data stack holds `[ 7, 25 ]`, the return stack holds the handle for 3 and one job is live. After subtraction the stacks are `[ 7, 16 ]` and `[ ]` with zero jobs. | Inserting `swap` before `-` gives `[ 7, -16 ]`. |
| D37 | The worker starts with just 8. Its depth is 1, so the result is 9. The faulty worker counts the parent's 77. | Ordinary `execute` sees both values and gives 10. |
| R37 | `: sq ( i32 -- i32 ) dup * ; export : twice ( i32 -- i32 ) ' sq spawn join dup + ;` | The result is an integer, so it can be copied. The original tries to copy the handle. Inputs −3 and 0 return 18 and 0. |
| W37 | `: measure ( String -- i32 ) & len nip ; export : summarize ( i32 -- i32 ) "é" string ' measure spawn swap IF "four" string ELSE "!" string THEN ' measure spawn join swap join 10 * + ;` | Inputs 0, 1 and −1 give 21, 24 and 24. A swap just before `10 *` reverses the weights and gives 12, 42 and 42. |

## Phase 16 · Channels

Try [lesson 80](phase-16.md#80--when-can-a-send-finish) before these checks. Use separate submissions or programs.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T38 | The first `recv` moves 7 into the slot, completing the send. The second empties it. The handle on the return stack remains joinable. Final stacks are `[ 3, 7 ]` and `[ ]`. | Joining before the first receive deadlocks. Joining after either receive works. |
| D38 | The first close cancels a blocked send, so its join fails. In the second case the receiver has taken 1 and promoted 2. Closing it discards 2. The sender is recoverable and the stack holds `[ 1 ]`. | Try `cancelled()` in the work fixture and `delivered()` in the transition fixture. |
| R38 | `export : pair ( -- i32 ) 5 channel 8 send >r recv swap r> join close recv swap close - ;` | The answer is −3. An extra `swap` before subtraction gives 3. The original checks but traps at the early join. |
| W38 | `export : lengths ( -- i32 ) "é" string channel "🙂" string send >r recv & len nip swap r> join close recv & len nip swap close swap 10 * + ;` | Two bytes followed by four give 24. Reversing the strings gives 42. Counting Unicode scalar values would give 11 in either case. |

## Phase 16 · Testing two compilers

Try [lesson 81](phase-16.md#81--can-two-compilers-agree-and-still-be-wrong) first. Take an output snapshot before each call to `current`. Start each exercise in a fresh instance.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T39 | 4 and `[65]`, trap and `[]`, 2 and `[65]`. Both pointer and length must be zero after the trap. | Returning the previous nonzero pointer with length zero would look empty to a decoder. |
| D39 | Use `export : current ( -- i32 ) saved @ ;`. The first saves 2, 2, 4. The second saves 4, 4, 2. | Results and output match T39 for both. A fresh instance gives 5 throughout. |
| R39 | `export : attempt ( i32 -- i32 ) dup saved ! 65 emit 8 swap / ;` | With `swap` expect T39 and cells 2, 2, 4. Without it all three results are zero, every call emits 65 and the cells are 2, 0, 4. |
| W39 | `5 variable saved export : store-ratio ( i32 -- i32 ) dup saved ! 65 emit 12 swap / ; export : current ( -- i32 ) saved @ ;` | Results and bytes match T39. Cells are 3, 3, 6. Replacing the first body with `65 emit 12 swap / dup saved !` gives the same results and bytes but cells 4, 4, 2. |

## Phase 16 · Choosing a backend

Try [lesson 82](phase-16.md#82--which-clock-matters) first. For T40 and W40, preserve the instance between calls.

| ID | Answer or example solution | Probes and controls |
| --- | --- | --- |
| T40 | The first call returns −2. Restarting the input sequence gives −1, 10, 0, 11. The final packed value is 11. | A fresh instance for the four inputs gives −2, 10, −1, 11 and a packed value of −89. |
| D40 | The direct median is about 31% lower, but 34.87–73.38 ms overlaps 52.61–63.68 ms. The decision rule gives no clear winner. | Changing the direct maximum to 49 ms would separate the ranges and pass both criteria. |
| R40 | `export : portion ( i32 -- i32 ) dup 0= IF drop 0 ELSE 100 swap / THEN ;` | The original consumes the divisor in `0=`. On 0, 4, −5 and 3, expect 0, 25, −20 and 33. Swapping the division operands gives zero on all four. |
| W40 | `0 variable hits export : count-hit ( i32 -- i32 ) IF hits @ 1+ hits ! THEN hits @ ;` | Inputs 0, 1, −1, 0 return 0, 1, 2, 2. Testing `0>` instead of nonzero gives 0, 1, 1, 1. |

## Phase 17 · Browser compilation

Use the JavaScript console in [Lesson 83](phase-17.md) with a fresh engine.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T41 | The new call starts with `[ 3, 4 ]`, then leaves `[ 7 ]`, `[ 7, 7 ]` and `[ 49 ]`. The host receives 49. The REPL still holds 9. | With `+` alone the result is 7. Neither call adds a result to the REPL. |
| D41 | Source 3, Base. Line 5 column 5 drops an owner still borrowed at line 3 column 16. Dependency order puts Base first internally. | Removing Base changes the failure to a link error in Double, source 2, line 2 column 8. Restoring unmodified Base gives `combined(4) = 20`. |
| R41 | `: session-only ( -- i32 ) 7 ; export : hidden ( -- i32 ) session-only ;` returns 7 from `hidden()`. | The REPL dictionary is private. Appending the definition changes the unknown word to a forbidden forward call. |
| W41 | Attach `module: Rates pub : twice ( i32 -- i32 ) 2 * ; ;module` to `use: Rates export : cost ( i32 -- i32 ) twice ;`. | Expect −6, 0, 8. Using `2 +` gives −1, 2, 6. Both give 4 for input 2. |

### Editor revisions and locations

Use [Lesson 84](phase-17.md#84--which-edit-produced-this-module) and the **Compile** action.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T42 | Compile preserves `[ 9 ]`. Run starts fresh and leaves `[ 49 ]`. Retain the newer attempt’s error and no artifact. | A revision check alone would accept a late success from the same revision. |
| D42 | Select `[39,46)`. The emoji uses four UTF-8 bytes, two UTF-16 units and one source column. | Using `[41,48)` on the textarea selects `ssing ;`. The diagnostic still says line 2, column 27. |
| R42 | `: conflict ( -- ) "é" string & swap & drop swap drop drop ; export : answer ( -- i32 ) 42 ;` | The bad step sees `[ shared-reference, owner ]`. A second drop cannot repair discarding the owner first. |
| W42 | Attach `module: Rates pub : twice ( i32 -- i32 ) 2 * ; ;module` to `use: Rates export : price ( i32 -- i32 ) twice 3 + ; : main ( -- i32 ) 5 price ;`. | Expect −3, 3, 13. Changing `2 *` to `2 +` gives 2, 5, 10. Run while viewing the library to check the full project. |

### Cancellable workers

Use [Lesson 85](phase-17.md#85--who-can-stop-a-loop) and the **Call** buttons.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T43 | The console holds `[ 10 ]`. Both calls print A and return 1. | Continuing in one interactive session would allow the second increment to see the first. |
| D43 | Only successful returns publish text. The trap ends the call. Each later call gets a fresh instance with count initially 0. | If the instance retained the write, the next increment would return 2. A system that rolled the write back could also return 1. Call `tick` twice successfully to distinguish ordinary state reuse. |
| R43 | `export : risky ( -- i32 ) 88 emit 7 3 / ;` prints X and returns 2. | `3 7 /` compiles and prints X but returns 0. |
| W43 | `export : speak ( -- i32 ) 955 emit 128578 emit 0 ;` prints `λ🙂`, six UTF-8 bytes, and returns 0. | `export : speak ( -- ) 955 emit 128578 emit ;` prints the same six bytes and returns no value. |

### Arguments and downloads

Use [Lesson 86](phase-17.md#86--which-program-did-you-download). Check text including the space before each newline.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T44 | `[ −17 5 ] → [ −2 −3 ] → [ 1 ]`. Reversed, `[ 5 −17 ] → [ 5 0 ] → [ 5 ]`. | Squaring either difference gives 484. |
| D44 | Only `-2147483648` and `+2147483647` qualify. Require signed decimal syntax and range before dispatch. | `Number("")` gives 0, `Number("1e2")` gives 100 and `Number("0x20")` gives 32. `parseInt("12x", 10)` gives 12. |
| R44 | `export : risky ( i32 -- i32 ) dup 0= IF drop 0 ELSE 88 emit 8 swap / THEN ;` | Zero returns 0 with no text. −2 returns −4 and prints X. Moving `88 emit` before the guard prints X even on zero. The original traps on zero and publishes neither channel. |
| W44 | `export : diff ( i32 i32 -- i32 ) - dup . cr ;` | Expect 5 and `"5 \n"`, −5 and `"-5 \n"`, then 0 and `"0 \n"`. A leading `swap` still passes the equal-input probe. |

### Testing an offline compiler

Use [Lesson 87](phase-17.md#87--can-a-working-download-be-wrong) and the [browser checks](../../tests/compiler_offline.py).

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T45 | The console holds 9 before the interrupt, 10 after `1 +`, 10 after Stop, `report` and Reset build, then 30 after `triple`. Run leaves 7 in a new session. | The compiled call shows `"A   B\nAB\n7 \n"` and 7 in the build panel. Run puts the same text in the console. Reset session would have discarded `triple`. |
| D45 | Fail on the attempted request. Observe from the start in fresh profiles. Allow hosted assets from the local server until ready. Block networking before supplying the standalone HTML. | A failed fetch can leave a correct answer on screen. Check the attempted URL even if no bytes arrive. Match any local worker script request against an observed worker. |
| R45 | `diff(-17, 5)` gives −12 and `"-12 \n"` with addition, −22 and `"-22 \n"` with subtraction. Both operations consume two i32s and leave one. | Both versions return −17 with second input 0. `report` does not use the edited helper. |
| W45 | `export : adjust ( i32 i32 -- i32 ) 2 * - dup . cr ;` | Expect −27, 39 and −10. Each prints its decimal representation, a space and a newline. `- 2 * dup . cr` yields −44, 44 and −10. The final probe alone misses the error. |

## Phase 18 · Standard library

Use [Lesson 88](phase-18.md), the [source](../../stdlib/numeric.kf) and the [example](../../examples/clamp.kf).

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T46 | `[ 99, 10, -1 ]`. At `max` the return stack holds the saved candidate 10 below the upper bound 10. | Repeat the second call with `5 0 10` to distinguish the copies. The return stack then holds 5 below 10. |
| D46 | Supply `--stdlib numeric` to `check`. In the terminal enter `use: Numeric` before the call. | The qualified call still requires an import. With both steps it gives 5. |
| R46 | `use: Numeric export : clamp ( i32 i32 i32 -- i32 ) Numeric::clamp ;` | The short call resolves to the root word itself and recursion is rejected. Expect 5 and 10. A body of `>r max r> min` gives 0 and 10. |
| W46 | `use: Numeric export : valid? ( i32 -- i32 ) 0 100 in-range? ;` | Expect 0, −1, −1, −1, 0. Inserting `rot` gives −1, −1, 0, 0, 0. Testing only 0 and 101 misses it. |

### Text and byte ranges

Use [Lesson 89](phase-18.md#89--when-is-one-byte-too-few) and the [range checks](../../tests/ranges.rs).

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T47 | `[ String("é!"), 3 ]` then `[ String("é!"), String("é") ]`. The failed line restored the count. | Without the second `drop` the checker finds an integer in the source position. |
| D47 | `use: Bytes 2 buffer 2 buffer & >r r> drop 0 0 2 copy-range CopyResult.*` | The saved shared loan blocks moving the destination. Moving `drop` after the call is too late. |
| R47 | `use: Text export : sizes ( i32 -- i32 ) >r "é!" string r> prefix PrefixResult.* & len nip swap & len nip 10 * + ;` | Expect 30, a trap, 32 and 33. Selecting just the part and repeating its length gives 0, a trap, 22 and 33. |
| W47 | `use: Bytes export : transfer ( i32 i32 i32 -- i32 ) >r >r >r 3 buffer &mut 0 1 b! &mut 1 2 b! &mut 2 3 b! 3 buffer &mut 1 7 b! r> r> r> copy-range CopyResult.destination & 1 b@ nip ;` | Expect 1, 3, 7 and a trap. Swapping the offsets before restoring the count gives 3, 1, 7 and a trap. |

### Typed sequences

Use [Lesson 90](phase-18.md#90--who-owns-the-last-label) and the [sequence tests](../../tests/sequences.rs). Supply `--stdlib sequences` for T48, D48 and W48.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T48 | `[ 99, 7, 1 ]` | `drop` leaves `[ 99, 7, Sequences::Ints(1/2) ]`. The collection still owns 3. |
| D48 | `use: Sequences 2 Ints & >r r> drop &mut 7 Ints.push &mut Ints.pop nip` | Expect 7. Moving a loan to the return stack keeps it live. Waiting until after the push to end it blocks `&mut`. |
| R48 | `record: Label ( s String ) ; sequence: Labels Label ; export : take ( -- i32 ) 1 Labels &mut "é🙂" string Label Labels.push &mut Labels.pop nip Label.s & len nip ;` | Expect 6. `& 0 Labels.at` fails the copyability check. An empty pop passes checking but traps at runtime. |
| W48 | `use: Sequences export : pair-code ( i32 i32 -- i32 ) int-pair &mut Ints.pop swap &mut Ints.pop nip 10 * + ;` | Expect 37, 73 and 44. Adding `swap` before `int-pair` gives 73, 37 and 44. The equal pair hides the mistake. |

### Ordered maps

Use [Lesson 91](phase-18.md#91--is-zero-a-missing-key), [the map tests](../../tests/maps.rs) and `--stdlib maps`.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T49 | `[ 99, 7, -1, 0 ]` | Index 1 gives `[ 99, 0, -1, 0 ]`. Updating a key keeps its original position. |
| D49 | `use: Maps 1 StringMap &mut "id" string "é🙂" string StringMap.put &mut "id" string StringMap.remove & len nip swap & len nip` | Expect `[ 6, 0 ]`. The checker rejects copying an owned string with `get`. Removing from an empty map instead fails at runtime. |
| R49 | `use: Maps export : known ( i32 -- i32 ) >r "k" string r> one-entry & "k" string IntMap.has? nip ;` | Expect −1 on all three calls. Testing the value for nonzero gives 0, −1 and −1. |
| W49 | `use: Maps export : first-after ( i32 i32 -- i32 ) >r >r 2 IntMap &mut "A" string r> IntMap.put &mut "B" string r> IntMap.put &mut "A" string IntMap.remove >r &mut "A" string r> IntMap.put & 0 IntMap.key-at >r & r> IntMap.get nip ;` | Expect 7, 3 and 4. Index 1 gives 3, 7 and 4. Reinserted A now follows B. |

### Collection algorithms

Use [Lesson 92](phase-18.md#92--what-can-the-callback-see), the [algorithm tests](../../tests/algorithms.rs) and `--stdlib sequences --stdlib maps`.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T50 | `[ 99, 137 ]` | The accumulator goes from 1 to 13 to 137. Without `swap` it becomes 31 then 101. Both versions preserve 99. |
| D50 | `use: Sequences [ { drop } ] make each-int walk 3 Ints &mut 3 Ints.push &mut 7 Ints.push walk &mut 2 Ints.push sum` | Expect `[ 12 ]`. In the original, `>r` saves the copy and `&mut` has no owner to borrow. Moving the append after `walk` on a full `int-pair` instead fails at run time. |
| R50 | `use: Sequences [ { swap 10 * + } ] make fold-ints combine export : pair-code ( i32 i32 -- i32 ) int-pair 0 combine ;` | Expect 37, 73 and 44. The original also consumes two integers and returns one, but multiplies each digit by ten and gives 100, 100 and 80. |
| W50 | `use: Maps export : hits ( i32 -- i32 ) >r 2 IntMap "café" string tally "茶" string tally r> IF "café" string tally THEN & "café" string IntMap.get nip ;` | Expect 1, 2 and 2. Tallying `茶` in the branch gives 1 on all three calls. |

## Phase 19 · Packages

### Source packages

Use [Lesson 93](phase-19.md), the [library fixtures](../../examples/library) and [package tests](../../tests/packages.rs).

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T51 | `[ 99, 20 ]` | The two qualified calls give 8 and 12. Unqualified `scale` is ambiguous and the whole line fails. |
| D51 | `requires scale-base 1.0.0 Base` | The inspector rejects `Factor` at 6:27. It is a record inside Base. With explicit files the REPL gives 8 independently of the manifest. |
| R51 | `public Double double.kf` | The requested `base` matches `Base` under ASCII case folding. Both `./double.kf` and `src/../double.kf` fail path validation. |
| W51 | `use: Double use: Triple export : spread ( i32 -- i32 ) dup Triple::scale swap Double::scale - ;` | Expect −3, 0 and 7. Swapping the qualified calls gives 3, 0 and −7. Zero alone accepts both. |

### Package locks

Use [Lesson 94](phase-19.md#94--can-the-right-answer-hide-a-stale-lock) and the [lock example](../../examples/lock_packages.rs).

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T52 | `1.2.0, 1.10.0, 1.2.0` | The locked pin survives discovery. The update compares numeric components. Exact 1.2.0 then narrows the intersection. Choosing 2.0.0 would cross a major version. |
| D52 | Restore the exact locked bytes of `base.kf`. | Line endings affect the source digest. The raw REPL skips the lock. Updating would accept different bytes. |
| R52 | `requires scale-base 1.0.0 Base` | The two exact requirements now agree. `^2.0.0` still excludes 1.0.0. A failed update leaves the old lock intact. |
| W52 | `cargo run --quiet --locked --example lock_packages -- create lab.lock scale-double examples/library/base.kfp examples/library/double.kfp` | Replace `create` with `locked` to verify. Double is visible. Base is transitive. Omitting Base's manifest fails even though the caller cannot import it. |

### Offline bundles

Use [Lesson 95](phase-19.md#95--what-travels-with-a-locked-project) and the [bundle tests](../../tests/bundles.rs).

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T53 | Eight entries, one Base. `[ 4 ]` → `[ 4 4 ]` → `[ 4 8 ]` → `[ 8 4 ]` → `[ 8 12 ]` → `[ 20 ]`. | Inspection only lists three packages. Counting one Base per edge double-counts a shared file. A duplicate entry fails. |
| D53 | The rebuilt lock contains a different digest for Base. With both altered locks accepted, `6 7 +` gives 13. | Editing the source alone fails at the entry checksum. Recomputing that checksum moves the error to the lock. |
| R53 | Restore the reviewed `4 combined` caller and repack with the unchanged trusted lock. | `5 combined` gives 25 under the same lock. Verify the caller independently. A dependency update cannot restore caller bytes. |
| W53 | `./bundle inspect kforth.lock difference.kfb` prints scale-base, scale-double and scale-triple in that order, each at 1.0.0. | Supplying `difference.kfb` twice fails the expected lock header check. The result 4 appears only on execution. |

### Locked terminal projects

Use [Lesson 96](phase-19.md#96--which-project-changed) and the [project tests](../../tests/projects.rs).

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T54 | 32, 4, then −8. | `20 12 +` gives 32. The old difference is `12 8 -`. After its own update it becomes `12 20 -`. A new candidate alone changes neither result. |
| D54 | Base supplies the direct packages. The caller needs `root scale-base` for direct access. | Compare the two locks. Adding a manifest as a dependency alone gives no extra import permission. |
| R54 | `[ 7 ]`, then restore the exact original bytes and enter `.reload` to get a fresh `[ ]`. | `clear` changes the stack alone. Another reload still fails while the file differs. An update would accept the modified dependency. |
| W54 | `kforth project bundle b b.kfb` then `kforth repl --bundle b.kfb --lock b/kforth.lock`. Enter `main`. | A mixed `--lib` selection is a usage error. Substituting the bundle itself for the trusted lock also fails. |

### Offline playground projects

Use [Lesson 97](phase-19.md#97--what-survives-a-failed-open) and the [browser checks](../../tests/browser_bundles.py).

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T55 | `[ 20, 8 ]`, `[ 20, 8 ]`, `[ 4 ]`. | A failed open preserves the token. Successful verification changes the editor. Run commits a new session. |
| D55 | The artifact was built from earlier bytes. The altered dependency no longer matches the lock. | A caller edit also retires the artifact. The original dependencies still match, so a valid edited caller can run and travel. |
| R55 | **Libraries → Restore libraries → Done**, then Run gives `[ 35 ]`. | `14 21 +` gives 35. Reopening the original sample instead would discard the caller edit and return 20. |
| W55 | `kforth project inspect --bundle returned.kfb --lock trusted.lock` then `kforth repl --bundle returned.kfb --lock trusted.lock`. Enter `main`. | Expect 4 for Difference and 20 for Combined. Inspection alone prints the same dependency lock for both. |

## Phase 20 · Editor tools

Use [Lesson 98](phase-20.md) and the [workspace tests](../../tests/tooling.rs). Run `cargo run --locked --example workspace` and try the last word in a fresh REPL.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T56 | `[ A S ]`, `[ A S B ]`, `[ A S ]`. The last `drop` would release S while A survives. | Replacing the second `&` with `&mut` moves the error to line 3, column 10. |
| D56 | `(1, 16)` and `37..38`. The emoji needs two UTF-16 units and four bytes. The earlier line break adds a byte. | The saved file uses `(1, 15)` and `34..35`. Counting Unicode scalars gives the same CLI column for both files. |
| R56 | `swap drop drop` puts A on top, consumes A and then releases S. | `swap drop` leaves S. The checker reports one value instead of zero at `;`. |
| W56 | `: crab-len ( -- i32 ) "🦀" string & len swap drop ;` returns 4. Its emoji occupies two UTF-16 units. For `é` the lengths are 2 and 1. | `len drop` discards the number and leaves a String where the checker expects an i32. |

### Live diagnostics

Replay [Lesson 99](phase-20.md#99--what-clears-an-editor-error) with the [sample client](../../examples/lsp.py). Try W57 in a fresh terminal.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T57 | `[ S A ]`, `[ S ]`, `[ ]`. Publish an empty diagnostic list for version 2. Discard the late report. | Silence for the repair would preserve the old error. Returning stale findings would bring it back. |
| D57 | The client sends 221. Three bytes remain in front of the next frame. Use `len(body)` on the encoded bytes. | The truncated JSON returns `-32700`. The next header is malformed. Moving to UTF-8 editor positions does not fix the frame length. |
| R57 | Send a higher-version change with no range and text `: conflict ( -- ) "🦀" string & swap & drop swap drop drop ;`. | A further ranged edit cannot repair the missing base. Empty text produces `expected a word definition`. |
| W57 | `: twice-len ( String -- i32 ) & len swap & len swap drop + ;`. The results are 8 and 4. | Each `len` consumes its loan. Omitting the first `swap` tries to borrow an i32. |

### Call sites and ownership

Try [Lesson 100](phase-20.md#100--which-word-did-i-call) with the [client](../../examples/navigation.py). Use the library project for T58 and R58. Start a fresh REPL for W58.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T58 | `[ 4, 4 ]` → `[ 4, 8 ]` → `[ 8, 4 ]` → `[ 8, 12 ]` → `[ 20 ]`. Two calls to Double return a sum of 16. | Compare the target URIs. Both land at line 3, character 8, in different files. Bare `scale` is ambiguous and `Double::factor` is private. |
| D58 | The editor reused the first specialization. The second call takes and returns a move-only `Label`. Look up its checked operands. `dup` would copy an owner. | A single target is right for both calls. While the root fails to check, show `T -- T` as declared if the declaration is available. Guessing `i32` would wrongly permit a copy. |
| R58 | Replace `[23, 33)` with `Double::scale`. Finish with `: app ( -- ) "🦀" drop 4 Double::scale drop ;`. | The UTF-8 interval is `[25, 35)`. Replacing only `sc` repeats the qualifier. Adding only the terminator after completion leaves the call short of an integer. |
| W58 | `: label-size ( Label -- i32 ) keep Label.text & len nip ;`. At `len` the effect is `&String -- i32`. | Try `"café" string Label label-size`, then repeat for `"🦀"` and `""`. Expect 5, 4 and 0. Omitting `&` supplies an owner. Omitting `nip` leaves an extra value. |

### Interpreter stops

Use the [debug example](../../examples/debug.rs) as in [Lesson 101](phase-20.md#101--where-did-the-4-go). Give each complete expression as one quoted argument.

| ID | One solution | Probes and controls |
| --- | --- | --- |
| T59 | Before `r@` the stacks are `[10]` and `[8]`. Before `r>` they are `[18]` and `[8]`. Before `-` they are `[18, 8]` and `[]`. The result is 10. | `r@` copies the saved integer. Replacing it with `r>` consumes the 8 early. The checker rejects the second restore before the first stop. |
| D59 | The data stacks are `[10, 20]`, `[20, 10]` and `[10, 20]`. The return stacks are `[3]`, `[2]` and `[1]`. Resolve each old ID once using the same original mapping. | Rewriting A to B and then B to A rewrites both occurrences. A corrupted display can still accompany the correct result `[20, 10]`. Removing `swap` entirely yields `[10, 20]`. |
| R59 | `drop` destroys the owner while the borrow from `&` is live. Use `: size-of ( String -- i32 ) & len nip ;`. Before `len` the data stack holds the owner and its shared loan. Before `nip` it holds the owner and 5. Both return stacks are empty. | The checker rejects the original before execution. The repaired word returns 5 for café and 4 for 🦀. Inspect the slot of the owner and the target of the loan. |
| W59 | `: add-twice ( i32 i32 -- i32 ) >r r@ + r> + ;`. Before the second addition the stacks are `[13, 4]` and `[]`. The result is 17. | `-2 3 add-twice` returns 4. Inserting `swap` before `>r` instead doubles the first argument, giving 22 and −1 on these two probes. |

### Source breakpoints

| ID | Worked answer | Evidence and counterexample |
| --- | --- | --- |
| T60 | The pairs (main, share) are (`[]`, `[0]`), (`[0]`, `[4]`), (`[25]`, `[-5]`). The answer is 5. | Replacing 4 with 5 makes the second argument 5 and the last caller prefix `[20]`. The answer becomes 0. Listing `[0, 4]` for the second caller counts the same argument twice. |
| D60 | The adapter reused a reference across visits. Reject the old handle. Repeat `stackTrace` → `scopes` → `variables` from the new stop. | With no intervening step, the first and second stops have the same location and depth. A handle based on depth alone returned 4 through the old reference. A stop-specific handle failed as expected. |
| R60 | Division by zero discards the pending A. Use `: safe ( i32 -- i32 ) dup 0= IF drop 0 ELSE 100 swap / THEN ;`. | `65 emit 0 safe` publishes A then 0. Test 4 and −5 for 25 and −20. The original fails at column 15 before any stdout event. Returning zero unconditionally fails both nonzero probes. |
| W60 | Write `: raise-scale ( i32 i32 -- i32 ) >r 2 +` then `r> * ;` on the next line. Before `r>` the data and return stacks are `[11]` and `[4]`, then `[0]` and `[3]` on the other run. Results are 44 and 0. | Insert `swap` before `>r`. This still passes checking but shows `[6]` and `[9]` on the first run. Results become 54 and −10. |

### Debugging in Zed

| ID | Worked answer | Evidence and counterexample |
| --- | --- | --- |
| T61 | Before `len` the data stack holds the owner and its loan, and the return stack holds 4. The data stack then holds the owner and 5. The saved 4 stays put. `nip` is at line 5, column 9. The result is 9. | With `🦀` the count is 4 and the result is 8. Counting characters would incorrectly predict 8 for café and 5 for the crab. |
| D61 | `textDocument/publishDiagnostics` for version 14 with `diagnostics: []` clears version 13. Debug launches use disk. Check the same saved path with `kforth check` before and after saving the repair. | In [the trace](../tech-direction/zed.md#recorded-session), version 13 had an error and 14 cleared it. Keeping the older file on disk still fails checking. Reopening the debug panel cannot save a buffer. |
| R61 | `4 >r "café" string & len nip r> +` leaves 9. `len` consumes the loan before `nip` discards its owner. | The original destroys a borrowed string. `len drop` discards the byte count, so `+` encounters a String. |
| W61 | Write `: sized ( String i32 -- i32 ) >r &` then `len nip r> + ;`. Before `len` the owner and reference are on the data stack and −2 is on the return stack. | Café, crab and empty text give 3, 2 and −2. Replacing `+` with `-` passes checking but gives 7, 6 and 2. |

## Phase 20A · Assertions

Use the [test exercises](phase-20a.md) for the implementation trace.

| ID | Worked answer | Evidence and counterexample |
| --- | --- | --- |
| T62 | The prompt starts with `[ 42 ]`. Both sides produce 9. The report is `1 passed, 0 failed`. The final read gives `[ 42, 8 ]`. | Writing through to the expected side would make it compute 10. Replace `n @ 1+` with `n @` to observe the original 8. |
| D62 | Division consumes two operands. The missing dividend causes underflow. | `T{ 1 0 / -> trap }T` passes. `T{ 1 1 / -> trap }T` fails with actual `[1]`. |
| R62 | `test: size T{ "hé" string & len nip -> 3 }T ;` | `len` consumes the loan but leaves its owner. `nip` drops that owner. With 2 as the expectation, the three UTF-8 bytes produce a mismatch. |
| W62 | `test: pair T{ 5 9 swap -> 9 5 }T T{ 1 0 / -> trap }T ;` | Expecting `5 9` has the same sum and reverses the two slots. One case fails and the trap case still passes. |

## Phase 20B · Contracts and laws

Run each in a fresh prompt. These [lesson controls](phase-20b.md) are public. Keep future evaluation items separate.

| ID | Worked answer | Control |
| --- | --- | --- |
| T63 | `[ 42, 7 ]` after the failed guarantee. The repaired version gives `[ 42, 4, 9 ]`. | Predicting 9 after failure assumes the tentative store was committed. |
| D63 | Only zero applies, so 255 discards exceed 90 percent. Change both comparisons to `0>`. | At seed 42, 125 cases apply and 131 are discarded. Changing only the assumption now fails on 1. |
| R63 | `: keep ( s String -- r String ) requires{ s len } ensures{ r len } ;` | `"hé" string keep & len nip` leaves 3. `"" string keep` fails before the body. Reading s in the guarantee would retain a consumed owner. |
| W63 | `law: add-zero ( n i32 -- i32 ) assume{ n 0> } n 0 + n = ;` | `n 1 + n =` fails and reduces to `[1]`. Zero would violate the assumption. |

## Phase 20C · Goal words

Use `kforth repl` for T64 and D64. For R64 and W64 put each goal in its own fresh `goal.kf`. Use `kforth solve goal.kf --offline` and `kforth test goal.kf`. For R64 add `--replay bodies.txt` to solve with one proposed line per trial. These [practice cases](phase-20c.md) are public and excluded from held-out evaluation.

| ID | Worked answer | Control |
| --- | --- | --- |
| T64 | The failed open call leaves `[ 9 ]`. After solving, `7 twice` leaves `[ 9, 14 ]`. | Expecting `[ 9, 7 ]` assumes the failed submission committed its literal. |
| D64 | Use `using: dup +`. The empty body returns 3 and every nonempty sequence of `dup` alone grows the stack. | `dup *` allows a square, which gives 9 for 3. This search exhausts. |
| R64 | `& len nip` consumes the loan and drops the owner below the length. | `& swap drop` tries to drop the owner at byte 7 while the loan from byte 0 lives. `& len` leaves two values. |
| W64 | `goal: size ( String -- i32 ) using: & len nip T{ "hé" string size -> 3 }T ;` | Expecting 2 counts characters. No candidate in the bounded search passes that expectation. |

## Phase 20D · Model proposals and scoring

Use the [public controls](phase-20d.md). The pilot tasks are reserved and excluded from practice.

| ID | Worked answer | Counterexample |
| --- | --- | --- |
| T65 | 10 becomes 18 or 17. Only `7 +` passes. Replay sends zero requests. | An earlier failing body cannot win a tie. |
| D65 | 37 should become 38. The candidate returns 1. This is a false acceptance. | Calling it a checker failure ignores that the stack effect is valid. |
| R65 | Keep only `Withheld` as failure feedback alongside the previous public proposal. Check that distinctive hidden values and locations are absent from both serialized prompts. | Deleting only the expected value leaves the input exposed. |
| W65 | `test: negative T{ -6 adjust -> -5 }T ;` passes with `: adjust ( i32 -- i32 ) 1+ ;`. Risk is 2/31 or about 6.5%. | `drop 1` fails. Using 2/48 masks the risk. |

## Native terminal projects

| ID | Expected observation | Counterexample |
| --- | --- | --- |
| D66 | The goal remains open. Calling `bump` reports an unknown word and the stack remains `[ 42 ]`. Retry `.ai bump PROFILE` or use `solve bump`. | A verified `1+` installs the word; `4 bump` then leaves `[ 42, 5 ]`. |

## A future small-model trial

For the completed Phase 14 baseline see the [trial report](../evaluations/phase-14.md) and [scoring controls](../../tests/evaluation/README.md). The guidance below also applies to future comparisons.

1. Freeze the language revision, model version, decoding settings and allowed reference material. Start each prompt with a clean context. For a first attempt, supply just the language version and the prompt. Score an attempt with compiler feedback separately.
2. Report prediction, diagnosis, repair and writing separately. For code, record syntax and type acceptance, then behavior on multiple inputs. For printing words retain raw UTF-8 bytes, including trailing whitespace, and record the final stack independently. A valid signature alone earns no behavioral pass. Keep the response and first failing input so a human can explain the mistake.
3. Treat this public set as practice. For an independent evaluation, create new tasks after freezing the teaching materials. Hold back whole compositions of words, their tests and answers from the model. Changing a literal in a worked solution provides weak evidence of transfer.
4. For example, a learner who has seen individual stack shuffles and shared reads can be asked to combine them on an unfamiliar resource. Require the caller's extra stack value to survive. Keep that specific program and expected stack private until the run is complete.

## D67 · Owned Wasm export

Use [the byte-order exercise and its separate answer](wasm-exports.md). The host must receive [169, 195] for reverse-bytes on UTF-8 é and the original character for echo-text. Character reversal leaves this input unchanged. Omitting post-return prevents the next normal export. Run `python3 tests/components/owned.py target/debug/kforth` after building the CLI.

## T68, D68, R68 and W68

Use the [bowling exercises](cockpit.md) and [worked answers, controls and runner evidence](cockpit-answers.md).

## T69 and D69 · Direct Wasm state and result lifetime

Run the two commands in [Predict the next read](wasm-exports.md#predict-the-next-read). Check the rollback prediction against 37 and the premature scalar call against the raw host trap. Compare with the [worked answer](../evaluations/direct-owned-exports.md#worked-answer).

## T70 and D70 · Metered byte spans

Use the [scan exercise](byte-span.md) and [separate answers](byte-span-answers.md). Check both the returned offset and the charge for inspecting a nonmember.

## T71 and D71 · ARM64 result and failure paths

Use the [integer command exercise](arm64-integer.md) and [worked answers](arm64-integer-answers.md). Compare the flag through a bit mask and test output both before a successful return and before a zero divisor.

## T72 and D72 · Owned native resources

Use the [ownership exercise](arm64-resources.md) and [separate answers](arm64-resources-answers.md). Distinguish a moved handle from an independent clone, and a failed language probe from an absent runner record.

## T73 and D73 · Checked choices on Apple Silicon

Run both branches in the [portable vocabulary exercise](arm64-parity.md), change one quotation and compare with the [worked answers](arm64-parity-answers.md). The qualification gate also swaps the field weights and forces both worker completion orders.

## T74 and D74 · Installing and replacing a Mach-O command

Run the [offline kit exercise](arm64-delivery.md) and compare the old, failed and repaired builds with the [worked trace](arm64-delivery-answers.md).

## T75 and D75 · Linux status, results and shift bounds

Run the [Linux word exercise](linux-native-direct.md) and compare the ABI sentinel, trap and valid shift with the [worked answers](linux-native-direct-answers.md).

## T76 and D76 · Command charge sites and worker credit

Run the [command budget exercise](budget-policy.md). At step three, division sees a zero divisor. At a limit of two, the charge for division fails first. In D76 the blocked parent still owns its credit. Waiting for it could deadlock. The [worked answers](budget-policy-answers.md) trace the shared pool and the unwind control.

## T77 and D77 · Shared direct optimization

Trace all nine charges in [the exercise](shared-optimization.md). The subtraction yields 4, the inlined constant costs two steps and the final addition produces 42. For D77 give the original shift error and explain the failed assumption about a loop-carried count. Run the compiled exercise at both levels and check the [answers](shared-optimization-answers.md).

## T78 and D78 · Native register lifetimes and caller depth

Trace the public and private calls in [the native exercise](native-optimization.md) and predict 21 and 31. For D78 identify the register state an ordinary command result cannot check. The C control must detect the missing restore on both instruction sets. [Verified answers](native-optimization-answers.md)

## T79 and D79 · Tagged outcomes

Run the [enum exercise](tagged-enums.md), then compare the payload stacks and move-only repair with the [worked answers](tagged-enum-answers.md). The wrong overflow reply passes the first two notebook assertions. Removing its arm fails during checking. These distinguish behavioral testing from exhaustiveness.

## T80 and D80 · Typed options

Run the [scoreboard exercise](options.md). The stored zero and the absent key both become a count of one after a tally, so a tally result alone cannot establish which arm ran. The direct lookup assertions distinguish them. Compare the stack and owner traces with the [worked answers](option-answers.md).
