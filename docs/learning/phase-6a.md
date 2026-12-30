# Lessons 5–8 · Forth words in knotforth v0.4

[Earlier lessons](README.md) · [Stack effects](../tech-direction/prototype-contract.md#source-and-stack-rules) · [Practice prompts](practice.jsonl)

Use a fresh console for each lesson. Enter each line separately. Read the printed stack from left to right, with the top on the right. The playground inspector lists the top first.

## 5. When does a token become a word?

```forth
: 2-Times? ( i32 -- i32 ) DUP + ;  \ a name with punctuation
-3 2-times? ( ignored ; " )
SEE 2-TIMES?
```

1. Why is `-3` a literal while `2-Times?` is a word?
2. What does the second line leave? Does the quote start a string?
3. What spelling appears in `SEE`? What happens if you define `2-times?` again?
4. Why would removing all parenthesized text before parsing break this program?

<details>
<summary>Trace the parser</summary>

A decimal has digits and an optional leading sign. `2-Times?` contains other characters. The [scanner](../../src/syntax/mod.rs) consumes a complete token and tracks byte offsets into the original input. After a name the first opening parenthesis starts a required, checked signature. Later the scanner skips the entire comment through its closing parenthesis, including the quote.

The second line leaves `[ -6 ]`. The checker compares names without regard to ASCII case. The dictionary shows `2-Times?` and another spelling would be a duplicate definition. Try `"MiX ( )"` to see why lowercasing or stripping comments across the whole file would corrupt data.

Run `cargo test --lib comments_skip_raw_text`. Explore the [syntax questions](../../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-002.md#check-for-understanding).

</details>

## 6. Follow retained and copied IDs

```forth
1 2 3 4 2SWAP
2OVER
2DROP ROT -ROT
```

1. Predict all three stacks. Why would `1 2 2dup 2swap` make a weak test for `2swap`?
2. Which steps allocate new value IDs? Which keep every ID?
3. Compare `3 sample over` with `sample 3 over`. Which one can run?
4. Can `tuck` copy a reference? What about the integer in `sample 3 tuck`?

<details>
<summary>Trace one checked expression</summary>

Within one expression containing all three lines, the [checker](../../src/checker/mod.rs) assigns IDs as follows. The REPL starts a new frame at each submission, so numeric IDs themselves are local.

| Operation | Values | IDs |
| --- | --- | --- |
| Push four literals | 1 2 3 4 | 0 1 2 3 |
| `2swap` | 3 4 1 2 | 2 3 0 1 |
| `2over` | 3 4 1 2 3 4 | 2 3 0 1 4 5 |
| `2drop` | 3 4 1 2 | 2 3 0 1 |
| `rot` | 3 1 2 4 | 2 0 1 3 |
| `-rot` | 3 4 1 2 | 2 3 0 1 |

Swapping identical pairs would hide a missing operation. `StackWord` describes which inputs to keep, copy and discard. `over` copies the second item and `tuck` copies the top. Only integers and literal text can be implicitly copied. Thus `3 sample over` and `sample 3 tuck` both leave `[ 3, Image(256×256, RGBA8), 3 ]`. Copying the image or a reference is rejected. Try `cargo test --lib stack_copies_get_new_ids`.

</details>

## 7. Does destruction order matter?

```forth
sample & 2drop
sample & swap 2drop
sample & swap nip &mut invert & 0 0 red nip
```

1. Name the owner A and its loan L. What are the two orders immediately before `2drop`?
2. Which line fails? Does it change the next line's input stack?
3. In the third line, which value does each `nip` destroy?
4. Why is checking every owner before releasing any loans too strict?

<details>
<summary>Trace ownership</summary>

The first line reaches `[ A L ]`. Dropping L ends the loan, so dropping A is legal. The second reaches `[ L A ]`. Its top item A still has a live borrow. The checker rejects the submission at `2drop` with a note at `&`. The stack is still empty.

The third line again reaches `[ L A ]`. Here `nip` removes L and keeps A. After an exclusive inversion and a shared read the stack is `[ A 0 ]`. The last `nip` destroys A and leaves `[ 0 ]`. The [loan tracker](../../src/checker/loans.rs) must see each release in order. Run `cargo test --test repl stack_words_copy_only_selected_values`.

</details>

## 8. How deep is the stack inside a word?

```forth
: level ( -- i32 ) depth ;
: add-level ( i32 -- i32 ) level + ;
10 add-level 10 add-level +
```

1. Why does `level` observe different heights on two calls with the same nesting?
2. What answer would you get by counting only its local inputs?
3. Can `level` drop a caller's value just because it can count it?
4. Where does the extra argument go when a browser calls an exported word?

<details>
<summary>Trace the call boundary</summary>

The first `level` sees one value, so `add-level` returns 11. The next sees `[ 11 10 ]` and returns the count 2. Adding 10 gives 12. The final answer is 23. Counting only the local inputs of `level` would yield 20. Calling `drop` inside `level` would fail checking because it declares zero inputs.

The [interpreter](../../src/runtime/mod.rs) carries a caller height separately from call nesting and frame slots. The [Rust emitter](../../src/backend/mod.rs) adds a hidden parameter only to helpers that need it directly or transitively. Entry wrappers start with zero hidden values. An exported word's declared inputs still count. Run `cargo test --test repl depth_counts_live_stack_values` and compare `Caller-Depth` with `MAIN` in [stack.kf](../../examples/stack.kf).

</details>

## Try a change

Change one operation in [stack.kf](../../examples/stack.kf), predict which output will change and run the file. Compare your prediction with the [host checks](../../tests/hosts.py). Look up the source experiments behind [the checker questions](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-006.md#check-for-understanding) and [the playground questions](../../arrive/systems/081-freecast-core/advances/ADV-WEB-005.md#check-for-understanding).
