# Lessons 21–24 · Console output and the knotforth library in v0.4.4

Use a fresh [terminal or playground](../development.md#try-console-output) for each lesson. Write down the stack and the exact program text separately. In the traces, `\n` represents one line feed and the quotation marks delimit the text. See the [output rules](../tech-direction/repl-contract.md#program-output) and [three advances](../roadmap.md#phase-6e).

## 21. Where did the number go?

```forth
99 65 emit -7 . cr
.s
```

Which values are left for `.s`? Count the output bytes, including whitespace. What changes if you replace `-7 .` with `-7 dup .`?

<details>
<summary>Trace the stack and the buffer</summary>

| After | Data stack | Tentative text |
| --- | --- | --- |
| `99 65` | 99, 65 | `""` |
| `emit` | 99 | `"A"` |
| `-7 .` | 99 | `"A-7 "` |
| `cr` | 99 | `"A-7 \n"` |

The five bytes are `41 2d 37 20 0a` in hexadecimal. `.` consumes the integer and adds a space. `dup .` leaves the other copy for the caller, so the second version ends with `[ 99, -7 ]`. The checker knows the types and heights. The [runtime](../../src/runtime/output.rs) formats the actual value.

The terminal writes the program bytes in place of the usual stack echo for that line. `.s` is a console command that displays `[ 99 ]` without repeating the text. The browser shows the stack and the program text separately. Try `cargo test --test terminal terminal_prints`.

</details>

## 22. Can the interpreter take back a character?

Enter these lines one at a time.

```forth
77
65 emit 1 0 /
.s
233 emit 128578 emit cr
```

Predict what is visible after the division fails. How many bytes are in the final line? If the checker accepts `55296 emit`, why can execution still fail?

<details>
<summary>Find the last point at which the submission can fail</summary>

The second line would place A in the tentative buffer before division fails. The terminal reports the error and `.s` still shows `[ 77 ]`. The last line prints `"é🙂\n"`, six bytes in UTF-8. The character values are Unicode scalar values. The number 55296 fits an integer but starts the surrogate range, which `EMIT` rejects.

Even after interpretation, [the session](../../src/repl/mod.rs) checks retained images and strings. A direct write during `emit` would be visible too early. Try `cargo test --test repl late_rejection`.

| Fresh submission | Requested bytes | Published bytes |
| --- | --- | --- |
| `8190 spaces 233 emit` | 8,192 | 8,192 |
| `8191 spaces 233 emit` | 8,193 | 0 |
| `65 emit cr` | 2 | 2 |

The budget is shared by all words in one submission. The second line loses all tentative spaces. The next submission has a fresh allowance.

</details>

## 23. Which parts of the language can knotforth teach itself?

Enter `see emit` and `see spaces`. Then predict the two lines below. The [bundled source](../../src/checker/standard.kf) contains the exact definitions that the dictionary shows.

```forth
65 emit 3 spaces 66 emit cr
65 emit 0 spaces 66 emit cr
```

How does the second line avoid printing even one space? Write a word `dots ( i32 -- )` that prints the requested number of period characters, with no newline and no marks for negative counts.

<details>
<summary>Read an ordinary definition and adapt its loop</summary>

```forth
: space ( -- )
    32 emit ;

: spaces ( i32 -- )
    BEGIN dup 0> WHILE
        space 1-
    REPEAT drop ;
```

The first line prints `"A   B\n"`. The counter at the four tests is 3, 2, 1 and 0. The second line prints `"AB\n"`. Its first test fails. Each path drops the final counter. A negative input also fails the first test.

```forth
: dots ( i32 -- )
    BEGIN dup 0> WHILE
        46 emit 1-
    REPEAT drop ;
77 3 dots 0 dots -1 dots cr
```

Expect `"...\n"` and `[ 77 ]`. Using `.` would print a number and a trailing space. `46 emit` prints the punctuation mark itself.

The checker loads the library before user definitions. It checks the two sources separately so that a diagnostic such as the collision in [bad-library.kf](../../tests/fixtures/bad-library.kf) still points to line 2, column 5. Use `reset` and compare `see dots` with `see spaces`. Run `cargo test --test repl library_words`.

</details>

## 24. What does a Wasm call return after a trap?

Choose **Examples → Console output** and press **Run**. In the terminal you can enter the same definitions and final call.

```forth
: gap ( i32 -- )
    65 emit spaces
    66 emit cr ;
: report ( -- i32 )
    3 gap 0 gap
    7 dup . cr ;
report
```

Where is the 7 visible? How would you check the result of the [compiled example](../../examples/format.kf) in a browser? Suppose a second export writes X and then traps. What should a third, silent call publish?

<details>
<summary>Follow the same program through five paths</summary>

| Path | Program text | Result |
| --- | --- | --- |
| Terminal REPL | `"A   B\nAB\n7 \n"` on stdout | `.s` shows `[ 7 ]` |
| Browser REPL | The same string in `reply.output` | 7 on the stack |
| Native and WASI | The same bytes on stdout | `result: 7` and LF on stderr |
| Compiled browser Wasm | UTF-8 via the two output getters | `exports.report()` returns 7 |

The browser REPL runs the interpreter compiled to Wasm. The compiled program uses a Rust wrapper for each export. The [wrapper](../../src/backend/output.rs) clears old published text and interrupted writes before the next program call. Only a successful return publishes the new buffer. A silent call therefore publishes zero bytes even after a trap.

In the [output fixture](../../tests/fixtures/output.kf) try `letter()`, `risky(0)` and `quiet()` in order. Catch the trap in the host. The last result should be 9 with empty text. Reading only after the failed call misses a stale tentative X. Run `python3 tests/hosts.py` and see the [Wasm reading example](../tech-direction/prototype-contract.md#phase-6e-output). A new memory view is needed after growth.

</details>

Try the eight v0.4.4 [practice prompts](practice.jsonl) before reading the [checks](checks.md#phase-6e--v044).
