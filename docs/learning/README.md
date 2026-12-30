# Learn how knotforth works

The language is knotforth. Its command is `kforth`, so every command in these lessons starts with that word.

**Start with the [live Foundations learning path](foundations.md).** Six short notebooks take you from reading a stack to building a word, testing a decision, borrowing an owner, handling a [typed result](tagged-enums.md) and distinguishing a [missing score from zero](options.md). The bowling lab brings those skills together in a project you can compile and download.

- **Build something** with the [terminal project lesson](terminal-projects.md) or [review a proposal in the cockpit](cockpit.md).
- **Handle missing data** with [typed options and a scoreboard lookup](options.md).
- **Explore the internals** by following the checked word in the first exercise below, then [compare the two Wasm instances](phase-17.md).
- **Follow the development history** using the [roadmap](../roadmap.md) and the lesson archive.

<details>
<summary>Browse the original lessons by development phase</summary>

The archive begins with lessons 1–4, introduced in v0.3. Continue with [lessons 5–8 on Forth words in v0.4](phase-6a.md), [lessons 9–12 on numbers and flags](phase-6b.md), [lessons 13–16 on conditionals](phase-6c.md), [lessons 17–20 on loops and the return stack](phase-6d.md), [lessons 21–24 on output and the library](phase-6e.md), [lessons 25–28 on cells and buffers](phase-7.md), [lessons 29–32 on defining words, tokens and staging](phase-8.md), [lessons 33–36 on Rust bindings](phase-9.md), [lessons 37–40 on compile-time code](phase-10.md), [lessons 41–44 on records and generic words](phase-11.md), [lessons 45–48 on modules and libraries](phase-12.md), [lessons 49–54 on safe concurrency](phase-12a.md), [lessons 55–58 on browser interaction](phase-13.md), [lessons 59–62 on evaluating model answers](phase-14.md), [lessons 63–66 on model size and worked examples](phase-14a.md), [lessons 67–70 on performance and direct Wasm](phase-15.md) and [lessons 71–82 on control flow, stack depth, linking, output, storage, strings, records, bindings, tasks, channels, testing and measuring both Wasm compilers](phase-16.md). In [lessons 83–87](phase-17.md), compile in the browser, trace two independent stacks, repair a loan error, stop an endless loop, run a downloaded module and test a library edit offline. In [Lesson 88](phase-18.md), load a standard module and find a stack mistake that passes every clamp test. In [Lesson 89](phase-18.md#89--when-is-one-byte-too-few), recover from a split UTF-8 character and copy raw bytes. In [Lesson 90](phase-18.md#90--who-owns-the-last-label), move a record out of a sequence and account for every owner. In [Lesson 91](phase-18.md#91--is-zero-a-missing-key), distinguish a stored zero from a missing key and predict insertion order. In [Lesson 92](phase-18.md#92--what-can-the-callback-see), trace a callback and repair a frequency table. In [Lesson 93](phase-19.md), diagnose why a visible word can come from the wrong package. In [Lesson 94](phase-19.md#94--can-the-right-answer-hide-a-stale-lock), compare a locked build with an explicit dependency update. In [Lesson 95](phase-19.md#95--what-travels-with-a-locked-project), take a project offline and find out what a trusted lock covers. In [Lesson 96](phase-19.md#96--which-project-changed), update one of two projects and predict both stacks. In [Lesson 97](phase-19.md#97--what-survives-a-failed-open), move a project through the browser and test whether a token survives a failed open. In [Lesson 98](phase-20.md), follow two loan locations across unsaved edits and discard a late result. In [Lesson 99](phase-20.md#99--what-clears-an-editor-error), repair a borrow over the Language Server Protocol and distinguish an empty report from a cancelled one. In [Lesson 100](phase-20.md#100--which-word-did-i-call), compare two definitions with the same effect and one generic word with two effects. In [Lesson 101](phase-20.md#101--where-did-the-4-go), follow values between stacks and abort a tentative write. Use [Lesson 102](phase-20.md#102--why-did-this-reference-expire) to catch an expired debugger reference. In [Lesson 103](phase-20.md#103--why-did-the-debugger-stay-on-line-5), repair a loan and inspect both stacks in Zed. Each lesson starts with a prediction. Write down the stack after each token, run the example, then open the explanation. The rightmost value is on top. Start a fresh terminal for each lesson with `cargo run --locked -- repl`, or use **Reset session** in the [playground](../development.md#browser-playground) and enter each line in the console.

Try [five experiments before Phases 16–20](roadmap-16-20.md) to explore the planned compiler, library, package and editor work with today's CLI. Each experiment includes a counterexample and a separate worked answer.

To explore where the Rust toolchain enters the picture, try [the installation exercise](installation.md).

In [Lessons 104–110](phase-20a.md), write an assertion, diagnose an escaping owner, observe rollback, then compare correct and deliberately incorrect answers across all five runners.

In [Lessons 111–121](phase-20b.md), follow a loan through a contract, reduce a record counterexample and reproduce the same failure on five runners.

In [Lessons 122–134](phase-20c.md), constrain a goal, trace the search across two stacks, diagnose a rejected body and test a saved solution on five runners.

In [Lessons 135–139](phase-20d.md), inspect a repair request, compare a plausible mutant with a correct answer and compute false-accept risk.

Continue with the [Phase 20D model profile exercises](model-profiles.md) and [start a project and generate a terminal word](terminal-projects.md).

Try [five experiments before Phase 21](roadmap-20a-20e.md) to see how a checked word can still be wrong. Compare the stacks with the [worked answers](roadmap-20a-20e-answers.md) before reading the proposed syntax.

For the first Wasm component interface, [trace an owned byte or text export](wasm-exports.md) across a real host call.

Predict [which instruction fails first](budget-policy.md) before changing command budgets or optimizing a checked loop.

Trace [nine logical steps in a folded word](shared-optimization.md) and compare the two emitted commands.

</details>

## 1. From source text to a checked word

```forth
: twice ( i32 -- i32 ) 2 * ;
9 4 twice
```

1. Which values can `twice` see? What survives the call?
2. The signature looks like a Forth stack comment. What happens if you replace `2 *` with `drop "hi" string` in a fresh session?
3. Why would saving both lines as a source file fail `kforth check`?
4. What changes if the second line appears before the definition in a single submission?

<details>
<summary>Check your reasoning</summary>

The call consumes 4, leaving 9 below it, and returns 8. The console shows `[ 9, 8 ]`. The [parser](../../src/syntax/mod.rs) records the declared types and source spans. The [checker](../../src/checker/mod.rs) starts the body with exactly its declared inputs. In `check_word`, a stack of height one passes the count check but a returned `String` fails the type check at `;`.

A file contains only definitions. Interactive input allows an expression after definitions. Once `parse_input` begins reading the expression, it cannot switch back to definitions. The misplaced `:` is rejected as an instruction. To save a complete native program, use a second definition such as `: main ( -- i32 ) 4 twice ;`.

Try `cargo test --lib each_definition_is_checked_in_isolation`. Compare [the syntax advance](../../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-001.md) with [prompt checking](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-004.md).

</details>

## 2. Follow an instruction into Rust

```forth
: weighted ( i32 i32 -- i32 ) swap 2 * + ;
3 7 weighted
```

1. Which input is doubled? Which input pair would hide a missing `swap`?
2. Assign the arguments IDs 0 and 1. Which IDs appear after each instruction?
3. Why can both the interpreter and Rust emitter skip a physical swap?
4. If the backend emits no Rust for a shuffle, can adding shuffles still exhaust the REPL's instruction budget?

<details>
<summary>Follow the checked values</summary>

| After | Value IDs | Concrete values |
| --- | --- | --- |
| Entry | 0, 1 | 3, 7 |
| `swap` | 1, 0 | 7, 3 |
| `2` | 1, 0, 2 | 7, 3, 2 |
| `*` | 1, 3 | 7, 6 |
| `+` | 4 | 13 |

Equal inputs would hide the mistake. In [`check_body`](../../src/checker/mod.rs), the stack is a list of typed IDs. The next instruction already names the correct operands. [`Machine::run`](../../src/runtime/mod.rs) reads frame slots and [`emit_word`](../../src/backend/mod.rs) refers to Rust locals such as `v0`. The interpreter deducts a step before dispatch, even for a shuffle.

Add `: main ( -- i32 ) 3 7 weighted ;` to a file containing the definition. Build it with `kforth build` and inspect [the generated program](../development.md#build-and-run-the-math-example) for `wrapping_mul` and `wrapping_add`. Run `cargo test --lib arithmetic_wraps_and_stack_shuffles_only_change_operands`.

</details>

## 3. Which borrow is still alive?

```forth
sample & swap & drop drop
```

1. Name the owner A and its loans L1 and L2. What is the stack just before the final `drop`?
2. Which token blocks the operation? Which earlier token should the diagnostic identify?
3. How can you release both loans, keep A and then invert it?
4. In v0.4 `over` copies the second value. Which of `sample 3 over` and `3 sample over` is legal?

<details>
<summary>Trace the references</summary>

The trace is `[ A ] → [ A L1 ] → [ L1 A ] → [ L1 A L2 ] → [ L1 A ]`. The last `drop` tries to destroy A while L1 still exists. The error points to column 22 and the borrow note points to column 8. No image was created because checking failed before execution.

Run `sample & swap & drop swap drop &mut invert`. The extra swap exposes L1, which the second drop releases. [Loan tracking](../../src/checker/loans.rs) associates each reference ID with its owner across shuffles. See `cargo test --lib loans_end_by_identity_and_allow_independent_owners`.

The first `over` tries to duplicate an image owner and fails. The second copies 3. An explicit `clone` makes the cost of independent pixels visible.

</details>

## 4. Recover from a failed edit

Enter these lines separately, continuing after errors.

```forth
sample grayscale
: fresh ( -- i32 ) 9 ; &mut invert & -1 0 red
see fresh
& 0 0 red
```

1. Is the second line rejected by the checker or during execution? What has already happened by then?
2. What does `see fresh` report? What does the final read leave?
3. Why can the runtime keep a snapshot without copying every image on every read?
4. Replace `-1` with `0` and repeat from reset. Which two observations prove the submission committed?

<details>
<summary>Find the commit boundary</summary>

The coordinates have the right types. The tentative inversion changes the top-left red channel from 77 to 178 before the [image library](../../crates/kforth-image/src/lib.rs) rejects the negative x. The [runtime](../../src/runtime/mod.rs) shares the original buffer with a candidate until its first write. The [session](../../src/repl/mod.rs) discards the failed candidate, including its new definition. The word is unknown and the final stack is `[ Image(256×256, RGBA8), 77 ]`.

With x set to zero, the second line leaves the image and 178. `see fresh` now shows its definition. Replace the fourth line with `drop & 0 0 red` to remove the number and read the image again. Compare `cargo test --test repl image_edits_are_atomic_across_submissions` with `cargo test --lib snapshots_keep_reads_cheap_and_writes_independent`.

</details>

## Continue studying

[Review a word in the terminal cockpit](cockpit.md). Predict a stack and stored pin count, inspect the failing proposal, and compare exact UTF-8 bytes.

- Attempt the [practice prompts](practice.jsonl) before opening the [answer key and model evaluation guidance](checks.md). The same questions work for a human or a model.
- Read the [advance questions](../../arrive/systems/081-freecast-core/advances/ADV-CORE-004.md#check-for-understanding). Find their linked experiments with `cfunote list src/runtime/mod.rs` or read the [saved annotations](../../arrive/evidence/ADV-CORE-004.json) in any checkout.
- For a new concept, start with a minimal program, change one token, predict the failure and trace the responsible path. Record the explanation here and the observed decision or failed attempt at its source anchor. Link the relevant advance and test. Keep proposed words out of executable examples until they work.

On Apple Silicon, [trace an integer command](arm64-integer.md) from checked values through its Mach-O entry and output streams.

[Follow a buffer owner through a native call](arm64-resources.md), then predict what survives a failed probe.

Trace a record through a runtime-selected native word and force two worker completion orders in the [Apple Silicon parity exercise](arm64-parity.md).

[Build, copy and replace an Apple Silicon command](arm64-delivery.md). Use the build status, stdout and old executable to diagnose a failed rebuild.

[Trace a native word's status and result](linux-native-direct.md) using the reference backend before implementing the Linux ports.

[Follow a live native value](native-optimization.md) through registers, spills and calls, then corrupt a restore and observe the caller.

[Predict a native loop's next trip](native-loops.md). Trace signed rounding and a three-register exchange, then use spill pressure and a return-stack invariant to test where reuse is safe.
