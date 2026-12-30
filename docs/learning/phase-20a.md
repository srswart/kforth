# Phase 20A · Writing tests in knotforth

Start a fresh `kforth repl` for each exercise or use **Reset session** in the browser console. Enter each line separately. The rightmost value is on top. The [sample suite](../../examples/assertions.kf) also runs as a file. Predict each result before opening its answer.

## 104 · Which arrow divides the assertion?

[ADV-SYNTAX-008](../../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-008.md)

```forth
test: punctuation
    T{ "->" drop ( }T ) 7 ->
       7 }T ;
```

At which line can the prompt run this? Replace the last line with `7 -> 7 }T ;` and try again.

<details>
<summary>Follow the scanner</summary>

The quoted arrow is text. The first apparent closing token sits inside a comment. Only the arrow following 7 separates the sides. The final semicolon completes the submission. The prompt prints `1 passed, 0 failed`. A second separator is a syntax error. The [parser](../../src/syntax/assertions.rs) uses the same scanner as ordinary code, so it knows when a token is inside a string. At file EOF an unfinished assertion points to its opener. At the prompt the same input can continue.

</details>

## 105 · Can a test borrow the prompt stack?

[ADV-CHECKER-017](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-017.md)

```forth
42
test: length T{ "hé" string & len nip -> 3 }T ;
test: bad T{ drop -> trap }T ;
.s
```

Predict the last stack. Replace `len nip` with `len`. Does the runtime compare anything?

<details>
<summary>Trace a shared loan</summary>

After `string` the left stack holds an owner. After `&` it holds the owner and a shared loan. `len` consumes the loan and pushes 3, the UTF-8 byte length. `nip` discards the owner. Both sides finish with one integer. Omitting `nip` leaves a String, so checking fails. Each expression starts empty. The 42 cannot supply an operand for `drop`. This is a static error even with `trap` on the right. The last stack is `[ 42 ]`. The familiar Forth test delimiters surround two [separately checked frames](../../src/checker/assertions.rs).

</details>

## 106 · Should a passing write survive?

[ADV-RUNTIME-010](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-010.md)

```forth
7 variable n
test: writes T{ 8 n ! 65 emit n @ -> n @ 1+ }T T{ n @ -> 7 }T ;
test: oops T{ 9 n ! n @ -> 7 }T ;
n @
```

Which letter appears? Predict the two sides of the first assertion and the value after the failure.

<details>
<summary>Compare snapshots</summary>

The left reads 8. The right starts from 7 and computes 8. Both snapshots disappear, including the pending letter A. The second assertion reads 7. The next submission reports `expected [7], actual [9]` and leaves `[ 7 ]` for the final read. The [runtime](../../src/runtime/assertions.rs) also discards tentative buffer and UI changes. A prompt suite does not install definitions, even on success.

</details>

## 107 · Can execution continue after a trap?

[ADV-BACKEND-016](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-016.md)

```forth
: square ( i32 -- i32 ) dup * ;
test: safe T{ 1 0 / -> trap }T T{ 7 square -> 49 }T ;
test: unsafe T{ 7 square -> 1 0 / }T ;
```

Move the first two lines into a file. Compare `kforth test file.kf --target native` with the prompt. What does the third line change?

<details>
<summary>Separate the two kinds of failure</summary>

The first case expects a runtime error. The next uses 7 twice and returns 49. Both pass. In the third case the expression computing the expected value traps. That is a failed test. A missing compiler or runner is a host error. The [generated Rust harness](../../src/backend/harness.rs) gives each expression a separate invocation with no dependency on a source `main`. A failed invocation cannot lend its stack to the next one.

</details>

## 108 · Can a single result hide a swap?

[ADV-BACKEND-017](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-017.md)

```forth
test: order T{ 1 2 swap -> 2 1 }T ;
test: wrong T{ 1 2 swap -> 1 2 }T ;
```

Save the two lines together and run `kforth test file.kf --target wasm-direct`. Why would checking only the sum miss the mistake?

<details>
<summary>Follow the result slots</summary>

The result slots still hold 1 and 2, but the checker orders them as the second slot followed by the first. The second test reports `expected [1, 2], actual [2, 1]`. Both sums equal 3. The [direct compiler](../../src/backend/direct.rs) stores integers in stack order and exposes small getter functions in test modules. Production exports stay unchanged.

</details>

## 109 · Which command actually tests the answer?

[ADV-CORE-013](../../arrive/systems/081-freecast-core/advances/ADV-CORE-013.md)

Save this in `answer.kf`.

```forth
: answer ( -- i32 ) 42 ;
test: arithmetic T{ answer -> 41 }T ;
```

Run `kforth check answer.kf`, then `kforth test answer.kf`. Change 41 to 42 and repeat. Which command changes its verdict?

<details>
<summary>Read the evidence</summary>

Both programs have one ordinary word. Both sides leave one integer. Checking succeeds twice. Testing reports `expected [41], actual [42]` at line 2, column 18, then `1 passed, 0 failed` after the edit. A file with no tests produces a distinct error. A test file needs no executable entry point.

</details>

## 110 · Can five runners all be wrong?

[ADV-HOSTS-014](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-014.md)

From the repository root, run the same [15 assertions](../../examples/assertions.kf) on each path. See [runner requirements](../development.md#run-knotforth-tests).

```sh
kforth test examples/assertions.kf
kforth test examples/assertions.kf --target native
kforth test examples/assertions.kf --target wasi
kforth test examples/assertions.kf --target wasm
kforth test examples/assertions.kf --target wasm-direct
```

In a copy change 49 to 48. Should two agreeing implementations overrule that written expectation?

<details>
<summary>Check the control</summary>

Each original run reports `15 passed, 0 failed`. The single mutation leaves 14 passes and one failure. Even identical implementations could share a mistake. The [host test](../../tests/hosts.py) also reverses one pair and traps while calculating another expectation. The three changes produce 12 passes and three failures. Restoring the same file path must bring all 15 passes back. [Verification report](../evaluations/phase-20a.md)

</details>

Try [T62 through W62](practice.jsonl) before opening the [answer key](checks.md#phase-20a--assertions).
