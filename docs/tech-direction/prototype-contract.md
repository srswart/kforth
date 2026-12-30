# knotforth v0.12.0 prototype contract

The [math](../../examples/math.kf) and [text](../../examples/text.kf) programs below are acceptance fixtures for the [solution intent](../solution-intent.md). The [host suite](../../tests/hosts.py) runs both on all three targets.

The [numbers example](../../examples/numbers.kf) shows how division and flags work together. The [stack example](../../examples/stack.kf) demonstrates the Phase 6A vocabulary. The [image contract](image-resources.md) adds the image example, six image words and their release notes. The [REPL contract](repl-contract.md) describes interactive expressions.

## Goal words

```forth
goal: twice ( i32 -- i32 ) using: dup + T{ 3 twice -> 6 }T ;
```

A `goal:` declares a typed word without instructions. After its effect it may have an intent string, a nonempty `using:` list and `loops: allow` (each option at most once), contracts and inline assertions. End it with `;`. Supply at least one example or a linked law. Each actual expression must reach this goal alone among goals. Expected expressions, assumptions and goal clauses must be independent of goals. The checker associates a later law through resolved calls. A law reaching multiple goals is ambiguous. Fewer than three examples without a law cause a warning.

The checker freezes visible safe words at declaration time. Restrictions narrow earlier definitions, visible imports, reviewed builtins and bindings. The checker follows calls to reject hidden effects, other goals and unsafe dispatch. Candidate text consists of one body line up to 2,048 bytes and 24 tokens, with at most 512 bytes of string content. Integer literals and structured conditionals are permitted. Replay needs `loops: allow` for loops. The same stack, ownership, loan and return-stack rules apply as for ordinary words. Solve inputs are capped at 1 MiB and 64 goals.

Enumeration tries the empty body and then successively longer straight-line bodies up to six words. It uses the listed order or sorted visible vocabulary plus `0`, `1` and `-1` when unrestricted. A queue of at most 8,192 prefixes and 65,536 visits bounds exploration. Only feasible heights on both stacks reach full checking. Enumeration performs no merging based on example outputs. Search has eight rounds of at most 512 candidates each. CLI replay supplies one candidate per line and keeps the shortest passing body, breaking ties by input order. The CLI checks a 30-second deadline between operations. Exhaustion leaves the goal open and says nothing about longer solutions.

The [seven checks](specifications-and-synthesis.md#the-acceptance-gate) include direct Wasm comparison for examples. Contracts remain active. Seed 42 selects one third of examples rounded down for withholding, and independently seeds linked laws. Hidden failures reveal only a stage to the proposer. Resource limits and unsupported direct observations are inconclusive. An expected trap cannot stand in for a failed contract or an exhausted budget.

A saved row records qualified name, canonical specification digest, vocabulary digest, body and digest, policy and seeds, counts and proposer metadata. Treat the row as untrusted input. Recheck the specification and verify the body against the current vocabulary and behavior on executable reads. Static editor reads also require matching vocabulary. Accepted words lower to ordinary definitions. No solver runs inside the emitted program. See [usage](../development.md#solve-a-goal-offline) and [evidence](../evaluations/phase-20c.md).

### Native model fallback

Only `kforth solve … --model` enables a configured model fallback. Both provider formats return an untrusted body to the ordinary gate. The first acceptance ends model search. A passing enumeration needs no HTTP. Only explicit file replay compares several passing proposals. A saved model answer uses the same lock format with optional model identity. Verification requires no connection or key. The browser supports offline solutions only. See [configuration and limits](../development.md#try-a-model-proposal).

## Test declarations

A named `test:` block contains one or more `T{ actual -> expected }T` assertions and ends in `;`. Names identify private tests and are unique ignoring ASCII case within each module. The case-insensitive spellings `T{`, `}T`, `->` and `trap` are now reserved. Rename any old definitions with those names. Quoted text and comments retain their usual meaning.

Each expression starts with empty data and return stacks. Finish with the same number of integers on each side, including zero. End every loan, restore saved values and consume all owners. Compare from the bottom of the stack to the top. A single `trap` in place of the expectation requires a runtime failure on the left, including exhaustion of the guest instruction budget. It cannot hide a checking error. A trap while computing an ordinary expectation always fails.

`kforth check` validates test declarations. `kforth build` leaves them and test-only helpers out of the result. `kforth test` runs them and discards changes after each side. See the [example suite](../../examples/assertions.kf), [command guide](../development.md#run-knotforth-tests) and [prompt rules](repl-contract.md#testing-a-session).

## Contracts and laws

```forth
: step ( x i32 -- r i32 ) requires{ x 0> } ensures{ r x 1+ = } 1+ ;
test: step-zero T{ 0 step -> trap }T ;
law: forward ( n i32 -- i32 ) assume{ n 0> } n step n 1+ = ;
```

Ordinary definitions, including exports, can put an optional name before each type. Anonymous signatures still work. Slot names are ASCII case-insensitive, must be used and cannot shadow a word or another slot. A body has the same stack effect as before. Names are available only in private clauses. The spellings `requires{`, `ensures{`, `law:` and `assume{` are reserved. Use whitespace around the closing brace. Each clause occurs at most once, immediately after the signature, in the order shown.

A precondition sees input integers and temporary shared reads of resources. A postcondition sees saved entry integers and the result. Refer to an owned result by its new name. An input owner cannot be retained for a later check. Each predicate starts with empty data and return stacks and must consume all loans and leave exactly one integer. Pure arithmetic, control flow, comparisons, shared inspections and reviewed read-only bindings can participate. The checker follows helpers and possible execution tokens and rejects mutable cells, output, exclusive access, UI, tasks, channels, caller-dependent depth and unreviewed operations. An assumption follows the same purity rule.

Zero fails a contract. The interpreter checks at entry and before committing the result, including nested calls. A failed check identifies the clause and the call. The session keeps its previous stack, storage and output. Each compiled test enforces the same checks. Ordinary builds erase the checks by default. The [build mode](../development.md#replay-a-law) applies to exports too. Instrumented Wasm provides `__kf_contract()` and `__kf_call()` for programs with contracts. Read these after a trap, before the next invocation. A clause value of zero indicates no recorded contract failure. Nonzero offsets are one-based UTF-8 byte positions in the assembled source. A direct host invocation has no source call site.

A law has named inputs and one unnamed `i32` result. Its optional assumption and its body read generated slots on independent empty stacks. A false assumption discards the attempt. A false body or guest trap fails the law. Each trial starts at the same baseline. A law may call a stateful implementation under test. Input types are integers and finite records made of integers. Tuples flatten nested fields in declaration order, up to 1,000 integers per law. The suite and its private helpers have no ordinary exports.

Generator v1 produces 256 tuples. Its edge list begins with signed minimum and maximum, −1, 0, 1. For exponents 0 through 30 it adds the positive power, then its negative, each followed by its lower and upper neighbors, skipping repeats. For draw i and field j, both zero-based, the first 181 draws use `(i + 37j) mod 181`. Subsequent fields take the high signed half of successive SplitMix64 outputs, starting from the printed seed for each law. More than 90 percent discarded or zero applicable draws cannot pass. The first failure is reduced by testing zero, successive signed halves and a step toward zero, in order of magnitude. The runner cycles through fields with a budget of 256 additional tuples and retains the same failure class. The result can still have a smaller witness.

[Worked examples](../learning/phase-20b.md) · [Replay controls](../evaluations/phase-20b.md)

## First milestone · math.kf

```forth
export : square ( i32 -- i32 )
    dup * ;

export : calculate ( i32 i32 -- i32 )
    + square ;

: main ( -- i32 )
    3 4 calculate ;
```

## Second milestone · text.kf

```forth
: greet ( String -- String )
    "!" append ;

export : message_size ( -- i32 )
    "Hi" string greet
    &mut "?" push
    & len swap drop ;

: main ( -- i32 )
    message_size ;
```

The stack grows to the right. In this trace, S is the owner returned by `greet`.

| After | Stack | Active access |
| --- | --- | --- |
| `"Hi" string greet` | `S` holding `Hi!` | Owner available |
| `&mut "?"` | `S &mut(S) "?"` | Exclusive loan |
| `push` | `S` holding `Hi!?` | Owner available |
| `&` | `S &(S)` | One shared loan |
| `len` | `S 4` | Owner available |
| `swap drop` | `4` | String destroyed |

## Source and stack rules

The UTF-8 root file and any [explicit library files](#phase-12-modules-and-libraries) contain definitions of the form `[export] : name ( inputs -- outputs ) body ;` and [storage declarations](storage.md). Tokens are whitespace-separated. A definition can call earlier words. The native and WASI entry is a private `main ( -- i32 )`. A library can omit it.

### Phase 6A names and comments

- Word lookup, type names, commands and `export` ignore ASCII case. The dictionary, source diagnostics, text literals and Wasm export names retain their spelling. For example, call `2-Times?` as `2-times?` in knotforth and as `exports["2-Times?"](7)` in JavaScript.
- Names consist of printable ASCII characters excluding whitespace, `:`, `;`, `(`, `)`, `"` and `\`. The delimiter `--` and signed decimal tokens are unavailable as names. A sign followed only by digits or a sequence of digits must fit i32. Thus `-2` is a number and `-rot`, `2dup`, `2*` and `positive?` are words. Double quotes enclose single-line UTF-8 strings without escapes. The opt-in raw form `r#"{"key":1}"#` allows interior quotes and ends at the first `"#`.
- At a token boundary, `\` skips the rest of the line. A parenthesized comment ends at the first `)`, may span lines and does not nest. Inside a string both markers are literal. The first `(` after a definition name opens its mandatory checked signature. Put explanatory comments before the definition or after the signature.
- **Upgrade from v0.3** — Rename words that differ only by case or collide with new built-ins. Mixed tokens like `2abc` are now names. An unknown one fails lookup. An overflowing decimal still fails parsing.

User signatures permit `i32`, `String`, `Image`, `Buffer` and earlier [record](#phase-11-records-and-generic-words), [sequence](standard-library.md#sequences) or [map types](standard-library.md#ordered-maps), with zero or one output. Generic signatures can also bind `T`, `U` and `V`. Both Wasm emitters also accept owned `String` and `Buffer` alongside `i32` in export signatures. See the [owned export example](../llm-guide.md#export-owned-bytes-or-text). Other compiled targets support integer-only exports. The literal type `str` denotes static text. Reference types occur only in built-in effects. The letters below denote types in the table, with each occurrence of a letter representing the same type. `R` denotes an owned `String`, `Image` or `Buffer`.

| Word | Consumed → produced | Rule |
| --- | --- | --- |
| `+`, `*` | `i32 i32 → i32` | Wrap in 32 bits in every build profile. |
| `dup` | `T → T T` | Copy T if its type permits it. |
| `swap` | `A B → B A` | Reorder any two entries, including a borrowed owner. |
| `drop` | `T →` | Discard a scalar, end a reference or destroy an unborrowed owner. |
| `over` | `A B → A B A` | Copy A. |
| `rot` | `A B C → B C A` | Bring the third item to the top. |
| `-rot` | `A B C → C A B` | Move the top item under two others. |
| `nip` | `A B → B` | Drop A. |
| `tuck` | `A B → B A B` | Copy B and keep A between the two copies. |
| `2dup` | `A B → A B A B` | Copy both items. |
| `2drop` | `A B →` | Drop B first, then A. |
| `2swap` | `A B C D → C D A B` | Exchange two pairs. |
| `2over` | `A B C D → A B C D A B` | Copy A and B. |
| `depth` | `→ i32` | Push the number of live data stack entries, counting the caller prefix. |
| `string` | `str → String` | Allocate an owned UTF-8 string. |
| `clone` | `R → R R` | Keep the unborrowed original and produce an independent copy. |
| `append` | `String str → String` | Move the owner in, append the literal and return ownership. |
| `&` | `R → R &R` | Retain the owner and add a shared loan unless exclusively borrowed. Records, sequences and maps also support this operation. |
| `&mut` | `R → R &mut R` | Retain the owner and add a loan only if no other loan exists. Sequences and maps also support this operation. |
| `push` | `&mut String str →` | Append through the exclusive reference and end the loan. |
| `len` | `&String → i32` | Return UTF-8 byte length and end the loan. Trap if it exceeds i32 range. On a shared buffer loan count bytes, and on a shared sequence or map loan count live entries. |
| `utf8@` | `&String i32 → i32` | Read an unsigned byte and release the loan. |
| `utf8-bytes` | `&String → Buffer` | Copy the UTF-8 bytes to an independent owner and release the loan. |
| `utf8-prefix` | `&String i32 → String` | Copy a prefix ending at a valid UTF-8 boundary. End the loan. |
| `bspan` | `&Buffer &Buffer i32 → i32` | Starting at the offset, skip bytes whose entry in the 256-byte class table is nonzero. Return the first nonmember’s index or the input length. Both loans end. |
| `bcopy` | `&Buffer &mut Buffer i32 i32 i32 →` | Copy a [checked range](storage.md#checked-ranges) of bytes and end both loans. |

A prefix of `2` operates on pairs of typed values. Each item occupies one stack position regardless of its memory size. Integers, execution tokens, typed locations and static text permit implicit copies. A record permits a copy when all its fields do. A sequence or map is always a single owner, even when every value is copyable. Rotating an owner, even while borrowed, keeps its identity. A drop of a reference releases exactly that loan. Thus `sample & 2drop` succeeds, while `sample & swap 2drop` attempts to drop the owner first and fails. A word can count entries below its arguments with `depth` but cannot access them. Native and Wasm callers start with an empty prefix.

Only shuffling, taking further compatible shared loans and using existing references are allowed on a borrowed resource. Returning a reference or leaving an extra value on the stack is an error. Each failure should identify the file, line, column, offending token and reason. For a loan conflict also identify the active borrow site.

### Phase 6B integers and flags

These words operate on `i32` cells. The rightmost operand is on top. All integer results wrap to 32 bits. In particular, absolute value and negation of −2147483648 return −2147483648. A pair of results from a primitive is available inside a definition, even though a user word can still return at most one value.

| Words | Stack effect | Meaning |
| --- | --- | --- |
| `-` | `a b → n` | Subtract b from a. |
| `1+`, `1-`, `2+`, `2-` | `a → n` | Add or subtract one or two. |
| `negate`, `abs` | `a → n` | Change sign or take the absolute value. |
| `2*`, `2/` | `a → n` | Shift left one bit or shift right with sign extension. |
| `min`, `max` | `a b → n` | Select the smaller or larger signed value. |
| `/`, `mod`, `/mod` | `a b → q`, `a b → r`, `a b → r q` | Divide a by b. The quotient truncates toward zero. A nonzero remainder has the sign of a. |
| `*/`, `*/mod` | `a b c → q`, `a b c → r q` | Multiply a by b in 64 bits before dividing by c. |

For example, `-7 3 /mod` leaves `-1 -2`. The arithmetic shift `-7 2/` yields −4 while `-7 2 /` yields −3. A zero divisor is a runtime error. REPLs preserve the last committed stack, dictionary and image. A compiled command fails and a compiled browser call traps. Checking a file verifies types and never executes the division.

Predicates push `-1` (all bits set) for true and `0` for false. A flag is an `i32`. For example, `2 3 < 42 and` leaves 42. Bit operations act independently on all 32 bits.

| Words | Stack effect | Meaning |
| --- | --- | --- |
| `true`, `false` | `→ flag` | Push −1 or 0. |
| `=`, `<>`, `<`, `>`, `<=`, `>=` | `a b → flag` | Compare a with b as signed integers. |
| `0=`, `0<>`, `0<`, `0>`, `0<=`, `0>=` | `a → flag` | Compare a with zero. |
| `u<`, `u>` | `a b → flag` | Compare the same 32 bits as unsigned integers. |
| `within` | `x low high → flag` | Test the half-open interval from low inclusive to high exclusive, wrapping across zero. Equal endpoints give an empty interval. Compare unsigned distances from low modulo 2³². |
| `and`, `or`, `xor` | `a b → n` | Bitwise intersection, union or exclusive OR. |
| `invert` | `a → n` | Flip all bits of an integer. The existing `&mut Image →` effect still applies to an exclusive image reference. |
| `lshift`, `rshift` | `a count → n` | Shift left or right, filling vacated bits with zeros. A count outside 0 through 31 is a runtime error with the same recovery rules as division by zero. |

`-1 1 rshift` yields 2147483647. `-1 2/` preserves the sign and returns −1. The checker selects the meaning of `invert` before execution using the top type. An image owner or a shared image reference cannot authorize mutation. `see invert` shows both effects.

**Upgrade from v0.4.0** — Rename user definitions that have become built-ins, including any alternative ASCII spelling. For example, `2*` is now reserved even though it remains a valid lexical word.

### Phase 6C conditionals

`IF … ELSE … THEN` groups instructions inside definitions and prompt expressions. `ELSE` is optional. Each marker belongs to the innermost open conditional. Empty arms are valid. The parser accepts up to 32 nested control blocks in a body, counting loops and conditionals together. Text and comments can contain any marker.

`IF` consumes one `i32`. Zero selects the false arm. Every other flag selects the true arm. The checker verifies both paths from the stack after the flag is removed, even for a literal flag. An omitted false arm performs no operations. For instance, `5 1 IF 1+ THEN` leaves 6, while `5 0 IF 1+ THEN` leaves 5.

At `THEN`, both stacks must have the same height and corresponding types. Unchanged values keep their IDs. Each position with differing IDs receives a fresh ID and the selected value moves into it. This permits different unborrowed owners on the two paths. A live loan must have the same reference ID and owner ID in both arms, in matching positions. A borrow created inside one arm must end there. Even two independent borrows of the same owner cannot merge. Move a common borrow after `THEN` instead.

**Upgrade from v0.4.1** — The three marker names are now reserved in every ASCII case. Rename any earlier user definitions and calls, for example to `my-if`. The console still accepts `see IF`, `see ELSE` and `see THEN`.

The [guarded division example](../../examples/guard.kf) exports `share`. A browser can call `exports.share(0)`, `exports.share(4)` and `exports.share(-5)` to get 0, 25 and −20. The command targets print their sum, 5. Try the [worked traces](../learning/phase-6c.md).

### Phase 6D return stack

Each definition and each complete prompt expression starts with a private, empty return stack and must leave it empty. Each frame can save up to 1,024 values. The caller’s saved values and machine return addresses are inaccessible. `depth` counts only data values, including the caller’s data prefix. The two stacks are checked separately at `THEN`.

| Word | Data stack | Return stack | Effect |
| --- | --- | --- | --- |
| `>R` | `x →` | `→ x` | Save the top data value. |
| `R>` | `→ x` | `x →` | Restore the most recently saved value. |
| `R@` | `→ x′` | `x → x` | Copy a saved value under the same type rules as `dup`. |

Transfers change the position of a value while keeping its identity. An owner and a reference to it may occupy different stacks. Saving the reference keeps its loan active. `sample & >R drop` fails at `drop`. Saving the owner instead with `sample & swap >R width R> drop` leaves 256. Neither transfer requires a clone.

### Phase 6D loops

| Form | Test order | Exit |
| --- | --- | --- |
| `BEGIN test WHILE body REPEAT` | Run the test before each trip. Consume its top `i32`. | Zero exits immediately. Nonzero runs the body and repeats. |
| `BEGIN body UNTIL` | Run the body at least once. Consume its top `i32`. | Nonzero exits. Zero repeats. |

The first form permits one `WHILE` per `BEGIN`. The second form uses `UNTIL` alone. Blocks nest with `IF`. Text and comments retain their usual meaning. Both forms allow empty sequences if their stack effects are valid.

The checker compares both stack heights and types at `BEGIN` with the point of repetition, after the flag has been removed. Values can change. An outstanding loan must still have its original reference and owner in the same positions at the next iteration. Any loan created by the loop must end before it repeats or exits. Borrowing in the body and consuming the loan within the same iteration is valid.

The continuation receives the stacks left at the test after consuming the flag. For example, `BEGIN 9 >R 5 0 WHILE drop R> drop REPEAT R>` leaves `[ 5, 9 ]`. The body would restore two empty stacks before repeating. The first test already exits, so the final `R>` retrieves 9.

**Upgrade from v0.4.2** — Rename definitions or calls using `>R`, `R>`, `R@`, `BEGIN`, `WHILE`, `REPEAT` or `UNTIL` as user names, regardless of ASCII case.

The [sum example](../../examples/loops.kf) exports `sum-to`. In a browser call `exports["sum-to"](4)` for 10. The command targets print 10. Try [lessons 17–20](../learning/phase-6d.md) for both stacks and the [interactive budget](repl-contract.md#continue-a-loop) for runaway loops.

### Phase 6E standard library

The checker reads [standard.kf](../../src/checker/standard.kf) before checking user definitions. The library is embedded in the compiler and both interactive engines. Its definitions must be private helpers and can call primitives and earlier library words. They never run at load time. Rechecking and resetting a session never replay earlier calls. User source retains its own line and column numbering. A library error is located in `standard.kf`.

| Word | Stack effect | Behavior |
| --- | --- | --- |
| `space` | `--` | Write one ASCII space using `32 emit`. |
| `spaces` | `i32 --` | Consume a count and write that many spaces for a positive count. Zero and negative counts write nothing. |

Try `see spaces` in either console. [The example](../../examples/format.kf) uses `3 gap` and `0 gap` to print `"A   B\nAB\n"`, followed by `"7 \n"`. The entry result is 7. Use [the lessons](../learning/phase-6e.md) for the full trace.

**Upgrade from v0.4.3** — Rename existing definitions of `emit`, `cr`, `.`, `space` or `spaces` and their calls. These names are now taken in any ASCII case.

### Phase 7 typed storage

See the [storage contract](storage.md) for declarations, effects, budgets, migration and lifetime. Use `7 constant bonus` for a value and `3 variable n` for a location. `n @ bonus + n !` writes 10. A cell cannot be forged from an integer or exposed in an export.

`4 buffer` pushes a new owner. `4 buffer: data` declares an occupied slot. `data take-buffer &mut 3 42 b! & 3 b@ swap data !` leaves 42 and restores the owner. `len` also accepts `&Buffer`. A write consumes an exclusive loan, a zero-based index and a byte from 0 to 255. A read consumes a shared loan and an index. Bounds, byte values and slot occupancy are runtime checks.

### Phase 8 defining words

```forth
define: adder ( i32 -- i32 ) param + ;
2 make adder add-two
10 make adder add-ten
: main ( -- i32 ) 5 add-two add-ten ;
```

`define:` checks a template immediately. Its effect belongs to each new word. Each `param` stands for the same captured integer, supplied separately before `make`. A template must use `param` at least once. An ordinary word cannot use it. `make` names an earlier template, then a fresh private word. A literal is a signed decimal i32. The checker substitutes a literal instruction at every parameter site, including inside control flow. The example returns 17. Template bodies obey ordinary ownership, loan and source-order checks.

Templates cannot run directly. Both kinds of entry share the dictionary with ordinary words. Use ordinary definitions for `main` and exports. Rename older definitions called `make` or `param`. The dictionary allows 256 generated entries and 16,384 generated instructions in total. The interactive source limit still applies. A failed submission publishes none of its definitions.

### Phase 8 execution tokens

```forth
: inc ( i32 -- i32 ) 1+ ;
: dec ( i32 -- i32 ) 1- ;
export : choose ( i32 i32 -- i32 )
    IF ' inc ELSE ' dec THEN execute ;
```

`41 1 choose` gives 42 and `41 0 choose` gives 40. The separate tick word `'` consumes the next name as syntax and pushes an execution token (xt) for an earlier user definition, including a generated one. Primitives, templates, storage declarations, library helpers, forward and recursive references are excluded. Rename older user words called `'` or `execute`.

The token carries the entire input and output effect. Two tokens can join only when those types match, including the absence of a result. `execute` consumes the token and then exactly the inputs a direct call would consume, with the same loan, move, depth and return rules. Numbers cannot serve as tokens. Tokens may be copied, shuffled, saved on the return stack or retained on the interactive stack. User signatures, named cells and host exports cannot carry tokens. Each compiled dispatch can call only compatible words quoted in its own body.

Appending definitions preserves earlier identities. `clear` releases tokens with other stack values. `reset` and successful editor replacement discard the old dictionary and stack together. A failed edit preserves both.

### Phase 8 compile-time expressions

```forth
define: adder ( i32 -- i32 ) param + ;
[ 6 7 * ] make adder add-answer
: main ( -- i32 ) 1 add-answer ;
```

A bracketed expression can replace the literal before `make`. Start on an empty data and return stack. Leave exactly one `i32` and an empty return stack. Brackets are reserved standalone tokens. Nesting staged expressions and creating definitions inside them are unsupported.

Allowed operations include integer literals, constants, stack shuffles, arithmetic, comparisons, flags, bitwise operations, structured branches, loops, return-stack words and calls to pure earlier user definitions. Quotation and `execute` follow the same checks. Inspect all arms and quoted targets before evaluation, including paths that would be skipped. Text, output, library helpers, images, buffers and mutable cells are unavailable. Wrapping, division toward zero, zero-divisor errors and checked shift counts match runtime rules. The isolated evaluator has a shared limit of 4,096 executed instructions per dictionary and 64 nested calls. A failing operation and the name under construction are reported together.

The example specializes one ordinary integer literal 42. Only the addition runs when calling `add-answer`. The REPL caches successful captures with its append-only definition source. Later submissions retain the remaining budget. A failed submission discards tentative captures, work charges, changes to storage and output. Reset or successful replacement starts a new dictionary.

### Phase 9 Rust bindings

`crc32 ( &String -- i32 )` reads UTF-8 bytes using CRC-32/ISO-HDLC. A caller supplies a shared loan and receives the signed interpretation of all 32 bits. For example, `"123456789" string & crc32 nip` leaves −873187034. A bare owner, literal, exclusive reference or buffer reference fails the type check. Rename older definitions called `crc32`. The word is unavailable during staging.

The [binding contract](rust-bindings.md) specifies registry review, costs and dependency locks. See [checksum.kf](../../examples/checksum.kf) for four portable probes.

### Phase 10 compile-time programming

[Compile-time programming](compile-time-programming.md) gives complete examples. The [portable demonstration](../../examples/metaprogramming.kf) returns 42.

- `[ expression ] constant name` runs with empty stacks and must leave exactly one integer. It shares the purity rules and execution budget of `make`.
- `define: name captures( a i32 b i32 ) ( i32 -- i32 ) ... ;` declares immutable template slots. Use `param a` to emit a captured integer. Bind the bottom result to the first declared slot. Each name is unique within the header and must appear in the body. Bare `param` remains valid only in the original single-parameter form.
- `code( inputs -- output )` declares a code slot using ordinary word types and zero or one result. Supply `{ instructions }` in a bracketed argument, then use `splice name` in the template. Each group of integer arguments between quotations is evaluated separately. A splice consumes exactly the declared inputs, with the same ownership checks as a call. Helpers are private, with independent value IDs and saved stacks. They cannot be entered by name or captured by tick.
- `compiler: name ( inputs -- output ) actions ;` checks an instruction recipe. Each action is `literal i32`, `postpone word` or `postpone ' name`. Only earlier targets are visible. Direct control delimiters, raw source injection, recursion and direct interactive execution are unavailable. Replay in a definition rechecks arguments, moves and loans. Code generated inside a staged target still passes through the full purity walk.
- The 256 generated entries include each generated word and each private quotation. Their instructions and expanded compiler actions count toward the shared 16,384 limit. Nested compiler words allow 32 levels. Failed submissions publish no changes. Successful editor replacement or reset starts a fresh dictionary.

**Migration from v0.7.0.** Rename user definitions of `splice`, `{` and `}`. `literal` and `postpone` remain ordinary names outside recipes. The capture header uses `captures(` and `code(` as single tokens. Separate the closing parentheses, braces and brackets with whitespace.

### Phase 11 records and generic words

The [record example](../../examples/records.kf) and [generic example](../../examples/generics.kf) compile on all three targets. The [interactive lessons](../learning/phase-11.md) show the same operations at the prompt.

```forth
record: Point ( x i32 y i32 ) ;
record: Label ( at Point text String ) ;
generic: keep ( T -- T ) ;
: read-x ( Label -- i32 ) & Label.at Point.x nip ;
: main ( -- i32 ) 3 7 Point "hello" string Label keep read-x ;
```

Record fields have types `i32`, `String`, `Buffer`, `Image` or an earlier record. A record has at least one field. The record and field names use up to 24 ASCII bytes, starting with a letter and continuing with letters, digits or underscores. Name lookup ignores ASCII case. Names identify distinct types even when two layouts agree. Declaring `Point` also reserves its `Point.` prefix. A layout has room for 64 values, including the record itself and all nested fields. This bounds the size of a copy even for repeatedly nested records.

| Word | Stack effect | Ownership |
| --- | --- | --- |
| `Point` | `i32 i32 -- Point` | Consume x then y in bottom-to-top order. |
| `Label` | `Point String -- Label` | Move both inputs into one value. |
| `Label.text` | `Label -- String` | Consume the label, transfer its text and discard the other fields. |
| `Label.*` | `Label -- Point String` | Consume the label and move all fields back in declaration order. |
| `& Label.at` | `Label -- Label Point` | Keep the owner and end the shared loan by copying one field. |

A record permits `dup` and other implicit copies only if every field is copyable. A shared projection requires a copyable field. Trying `& Label.text` would move an owner through a loan and fails. A borrowed value cannot be moved into a record. Use `Type.*` to take ownership of all fields. Direct `clone` and `&mut` on the record itself are unavailable. Rebuild the value after changing an owned field. User-defined word signatures still have at most one result, so use a record to return several values together.

A `generic:` declaration uses one or more variables from `T`, `U` and `V` in its input effect. Those names are local to the generic signature and take precedence there over record names, ignoring case. A result variable must occur on the input side. The caller supplies the concrete types from its stack suffix. Every occurrence of a variable must agree. Variables accept the same types as fields and can also bind a named sequence or map. Execution tokens, cells, raw string literals and references cannot bind a type variable.

The checker resolves names at definition time and checks stack operations and ownership again for each distinct concrete input list on demand. An unused generic can therefore contain a type error discovered only by a later call. A generic word has no direct execution token. Quote a concrete wrapper instead. Staged expressions cannot run a generic specialization. A compiler recipe may emit a concrete call. The shared generation allowances include specializations and their checked instructions. Nested conditionals, loops and new specializations share a limit of 32 levels while the checker descends through their bodies. Repeated calls at the same types reuse a private word within a check.

To expose part of a record, extract a supported boundary value inside the exported word. A failed interactive call publishes neither its result nor a new checked effect.

### Phase 12 modules and libraries

```forth
module: Double
  : factor ( -- i32 ) 2 ;
  pub : scale ( i32 -- i32 ) factor * ;
;module
use: Double
export : twice ( i32 -- i32 ) Double::scale ;
: main ( -- i32 ) 4 twice ;
```

This program returns 8 and exposes only `twice` to a Wasm host. The [full example](../../examples/modules.kf) also defines `Triple::scale`.

| Construct | Meaning |
| --- | --- |
| `module: M … ;module` | A single namespace containing definitions and imports. Nesting, reopening a module and defining `main` inside it are errors. |
| `pub` | Prefix one declaration in a module, including a record, constant, generic or template. Other declarations are private to that module. |
| `use: M` | Bring a loaded module's public names into this scope from this point forward. Repeating the same import is harmless. Imports are local to each scope. |
| `M::word` | Select one word from the current module or a directly imported module. Works with `'`, `postpone` and `make` too. |
| `M::Point.x` | Read a field of a public record. Ordinary dotted word names take priority over projections. |
| `export :` | Expose a typed root wrapper to the host. A module's `pub` declarations alone add no Wasm exports. |

Modules use the record name convention of an ASCII letter followed by letters, digits or underscores, up to 24 bytes. Word names keep Forth punctuation. The separator `::` is valid only in references. All matching ignores ASCII case. Module and local type names both contribute to nominal identity. Public records make their constructors and projections available together. Ownership and borrow checks still apply.

A local declaration takes precedence from its declaration onward. Otherwise one directly imported public candidate may supply the name. Multiple candidates give an error at the use site with their qualified names. Earlier definitions keep their original bindings. The standard vocabulary is available in every scope. A module cannot implicitly reach the root program's own words. The [tests](../../tests/modules.rs) exercise tokens, staging, records and generic calls.

The CLI accepts explicit `--lib FILE` arguments and [bundled standard modules](standard-library.md) selected by `--stdlib NAME`. The browser receives text from user files, built-in examples or a selected standard module. No host searches paths, fetches packages or imports Rust crates through `use:`. Every supplied file contains exactly one module with its imports at the beginning. Inline modules in the root appear in dependency order. A supplied library may depend only on other supplied libraries.

The [loader](../../src/libraries.rs) considers all supplied modules, even unused ones, in case-folded name order. It follows each header's imports in source order and emits dependencies before their consumer. Reaching a finished dependency reuses it. Reaching a pending dependency reports a cycle such as `A -> B -> A`. Missing modules report an import path. Duplicate identities are rejected even when the file names differ. Module errors identify the module, line and column, while root errors use the caller's filename or editor. Loading and checking happen afresh for each project. See [the two callers](../../examples/library) and [interactive loading](repl-contract.md#project-libraries).

### Phase 12A tasks and channels

`A` and `B` below range over `i32`, `String` and records made entirely from transferable fields. The checker infers these internal types. User signatures cannot name handles or endpoints.

| Word | Stack effect | Rule |
| --- | --- | --- |
| `spawn` | `A xt -- Task<B>` | All possible targets must be eligible words with one input and one result. |
| `join` | `Task<B> -- B` | Consume one handle and collect the result. A failed job fails the submission. |
| `channel` | `A -- Receiver<A> Sender<A>` | The first message sets the type and fills the only queue slot. |
| `send` | `Sender<A> A -- Sending<A>` | The sender moves into a send operation. If the slot is full the operation waits. |
| `join` | `Sending<A> -- Sender<A>` | Recover the sender after delivery into the slot. |
| `recv` | `Receiver<A> -- Receiver<A> A` | Move out the oldest message and wake a pending send. |
| `close` | `endpoint --` | Consume either endpoint. Only a completed send returns a sender. |

Both `channel` and `send` also consume a `Task<A>` in place of `A`. Its result occupies the slot in send order. Receiving or discarding that slot collects the job. The creator must consume every handle or endpoint in its own frame, including on every branch and loop exit. Duplicating or dropping one is an error. See [worker rules, limits and failures](safe-concurrency.md) and [the example](../../examples/tasks.kf).

### Phase 13 browser interaction

In an interactive browser, `ui-button`, `ui-label` and `ui-canvas` yield handles confined to the current frame. `text!` and `marker!` stage view changes. `on-click` and `on-point` require a checked token consuming one or two integers respectively and returning no value. See [browser controls](browser-controls.md) for host availability, bounds, event data, replay and reset. The [coordinate library](../../examples/grid.kf) also works in compiled programs.

## Editor workspace revisions

The [Rust workspace API](../../src/tooling/mod.rs) checks complete files in memory. The [example](../../examples/workspace.rs) shows an unsaved loan error, a repair and a late check. File identities are stable strings supplied by the host. Use a full path or URI so files with the same basename remain distinct.

1. Choose `Encoding::Utf8`, `Utf16` (default) or `Utf32` for a workspace. Supply backing text with `set_disk`. Register a caller and all attached library identities, including transitive dependencies, with `set_root`. A locked caller uses `set_locked_root` with an existing [resolution](packages.md#dependency-resolution-and-locking) and a mapping from package name and module path to file identity.
2. `edit` overlays a complete buffer. Versions must increase until `close` restores the latest backing text. A new file can have only an overlay. Missing sources produce a diagnostic at byte zero. `remove_root` stops checking a caller.
3. Send `snapshot()` to a worker or check synchronously. A change invalidates the edited caller and every caller listing that file. Each affected root is reassembled and checked in full. Unaffected roots can reuse their previous results. Compile-time evaluation still follows the normal checker rules. No user entry point runs.
4. Call `accept` on the current workspace immediately before publication. A stale or foreign report returns `None`. A current report contains a revision and the first diagnostic for each failing root, ordered by caller identity. An empty list clears previous diagnostics. Hosts presenting diagnostics by file can group errors shared by multiple roots.
5. Use [`Snapshot::hover`, `definitions` and `completions`](../../src/tooling/navigation.rs) with the original file identity and a position in the workspace encoding. Each query shares the caller’s cached analysis. Check the revision before displaying results. A generated word can have two locations. When callers disagree about a shared file’s target, a query gives no destination. A missing or changed locked dependency blocks navigation in that caller.

The assembler orders modules by dependency. Each primary span, earlier loan or expansion site maps independently through the original attachment index. A staged division in a helper can put the primary error in a library and the generated name in its caller. Locations retain the file, open version if any, half-open UTF-8 byte span and a zero-based editor range. The [position conversions](../../src/tooling/position.rs) accept LF, CRLF and CR, including a final empty line. They reject partial characters, the interior of CRLF and out-of-range positions. Terminal line and column numbers remain one-based.

A locked selection seeds missing backing files with its recorded text. A differing overlay or disk copy produces an error at the first changed character, or at EOF for a truncated prefix. Restoring the pinned bytes allows checking again. Caller edits still obey direct package visibility. The workspace never rewrites a lock or reads a path.

## Build and host contract

```sh
kforth check examples/math.kf
kforth build examples/math.kf
kforth build examples/math.kf --target wasm
kforth build examples/math.kf --target wasi
kforth check examples/text.kf
kforth build examples/text.kf
kforth build examples/text.kf --target wasm
kforth build examples/text.kf --target wasi
```

`check` runs through semantic checking without Cargo. `build` defaults to native and accepts explicit `native`, `wasm`, `wasi` or the experimental `wasm-direct`. Use separate output directories by input and target under `target/kforth/`. Print the final artifact path on success. Report failures on stderr with a nonzero exit code and never return a stale artifact.

| Target | Build output | Execution oracle |
| --- | --- | --- |
| Native host | Binary for the default Rust target | Run it. Require exit 0 and stdout `49` followed by a newline. |
| Browser (`wasm-direct`) | Import-free `program.wasm` emitted inside knotforth | Use the same exports and check the [work limits](../evaluations/phase-16.md#where-the-answers-differ). |
| Browser (`wasm`) | `wasm32-unknown-unknown` cdylib | Instantiate bytes in a browser with no imports. Require `exports.square(12) === 144` and `exports.calculate(3, 4) === 49`. |
| WASI Preview 1 | `wasm32-wasip1` command | Run with Wasmtime. Require exit 0 and the same stdout as native. |

Generate an entry wrapper calling the internal `main` for both command targets. Require at least one explicit export for the browser. Keep implementation symbols separate from exported names and diagnose collisions with generated or runtime symbols. For text, expect `4` plus newline on the command targets and `exports.message_size() === 4` in the browser.

### Direct Wasm experiment

`kforth build examples/math.kf --target wasm-direct` runs the same file assembly, parser and ownership checker as every build. [`backend::emit_wasm`](../../src/backend/direct.rs) accepts only a checked module. A successful build writes `target/kforth/<source-id>/wasm-direct/program.wasm` and prints its absolute path. The normal `wasm` target still uses Cargo. The [Phase 16 decision](../evaluations/phase-16-performance.md) recommends direct emission for the upcoming browser compiler and leaves the CLI defaults intact.

- Public signatures accept `i32`, owned `String` and owned `Buffer` inputs and at most one such result. An owner crosses the core boundary as a pointer and byte count. For an owned result, the host reads the pair from a return record and releases it with post-return. Private signatures can also move buffers, strings, images, records built from supported types, named sequences and maps. Checked execution tokens can be used inside a word. They cannot cross a host or word boundary. At least one explicit export is required. Both routes use the same reserved-name checks and preserve spelling.
- Supported operations include integer literals, stack shuffles and copies, balanced return-stack transfers, direct calls, wrapping arithmetic, comparisons, bitwise logic, checked shifts, `within` and the division family. True flags are −1. Division widens to signed 64 bits before wrapping results. Division by zero and shift counts outside 0–31 trap.
- Integer `IF … ELSE … THEN` supports nesting, an omitted `ELSE` and any nonzero true flag. Each arm copies changed data and return-stack values into the same fresh result locals. Only the chosen arm runs. See [lesson 71](../learning/phase-16.md).
- Both [loop forms](#phase-6d-loops) preserve data and return values. On exit, the stacks retain the values after the test consumes its flag. On repeat, all changing values move simultaneously. A compiled module using tasks or channels meters steps across all emitted bodies. Other direct modules have no instruction meter.
- `depth` includes data below the current call and excludes the return stack. An internal call carries this count only when its target needs it directly or transitively. Public exports keep the declared arity. See [lesson 72](../learning/phase-16.md#72--what-survives-one-more-iteration).
- Source modules and explicit `--lib` files share the normal resolver. Integer constants, generated words, compiled quotations, compiler-word expansions and concrete generic instances can call one another. Templates, compiler words and unspecialized generics have no runtime entry.
- Each `execute` compares the selected checked word ID with compatible targets quoted in that body. A matching call uses the same argument order, result count and private depth convention as a direct call. No host function table is exposed. See [lesson 73](../learning/phase-16.md#73--which-word-does-execute-call).
- `emit`, `cr`, `.` and the linked `space` and `spaces` words use the [compiled output interface](#phase-6e-output). Only modules with output instructions in emitted bodies add the getters. The [direct helpers](../../src/backend/direct/output.rs) reserve bytes 1 through 8,192 of the first 64 KiB page. Two private globals track bytes written and bytes published. Each host call clears both counts. Only a successful return publishes the new count. The buffer may contain old or partial bytes outside the published range. See [lesson 74](../learning/phase-16.md#74--when-does-output-become-visible).
- [Typed storage](storage.md#direct-wasm-transactions) supports integer cells, owner moves, `clone`, loans, `len`, byte access and named buffers. Each successful host call commits its writes independently. A trap discards the attempt, including any text. [Lesson 75](../learning/phase-16.md#75--what-survives-a-failed-write) traces the two snapshots.
- [Owned strings](storage.md#direct-wasm-strings) support literals, `string`, `clone`, `append`, `&`, `&mut`, `push`, `utf8-prefix` and byte `len`. Each direct export has 4 MiB of text work, independent of output and buffer work. Ordinary Rust-backed Wasm exports have no corresponding text meter. [Lesson 76](../learning/phase-16.md#76--what-moves-when-a-string-grows) compares the boundary.
- [Records](#phase-11-records-and-generic-words) support construction, consuming field selection, full unpacking and shared reads of copyable fields. A record counts as one item for `depth`. Only a record whose fields are all copyable may be duplicated. A consumed record releases unselected owned strings, including nested ones. The [checker](../../src/checker/generic.rs) selects one private generic body per qualified word and ordered concrete input list. The direct compiler uses that checked ID even when two layouts agree.
- [Maps](standard-library.md#ordered-maps) accept owned string keys with exact UTF-8 equality. `has?` reports membership independently of the value. Only `remove` can extract an owned value. Both Wasm routes preserve [insertion order and work limits](storage.md#ordered-map-storage).
- [Sequences](standard-library.md#sequences) have one checked element type and a fixed capacity. `pop` consumes an exclusive loan and returns the element. Indexed access copies only copyable elements. See the [work limits and direct layout](storage.md#bounded-sequences).
- The [direct layout](../../src/backend/direct/records.rs) flattens fields in declaration order. The first field uses the checked local ID. Additional fields occupy private locals. Calls pass the first field as the usual parameter or single MVP result. The remaining fields travel in private globals shared by synchronous calls within the instance. Each receiver reads them before any other call. No record pointer crosses the public interface. [Lesson 77](../learning/phase-16.md#77--how-many-stack-items-is-a-record) shows how a missing transfer can expose an earlier call’s values.
- [Portable bindings](rust-bindings.md#direct-wasm-helpers) cover `crc32`, `sample`, `grayscale`, image `invert`, `width`, `height` and `red`. An image may move through a record or generic helper. Only `sample` creates an initial image in a compiled module. A bad coordinate or exhausted budget traps before commit. Direct calls meter 16 MiB of image work separately from text work. [Lesson 78](../learning/phase-16.md#78--what-crosses-the-binding-boundary) compares results and failure recovery.
- [Scoped tasks](safe-concurrency.md#direct-wasm-tasks) use `spawn` and `join` on one thread. A worker takes one transferable input, starts with a private stack and returns one transferable result. A public call has eight live slots, 64 starts, 100,000 steps, 4 MiB of text work and 1 MiB of transferred text. [Lesson 79](../learning/phase-16.md#79--when-is-a-task-finished) covers handle order, limits and recovery.
- [Capacity-one channels](safe-concurrency.md#direct-wasm-channels) transfer values or task results in order. `recv` makes room for a pending send. `join` recovers its sender. A blocked join, empty receive or closed-peer error traps without publishing output or committing changes. [Lesson 80](../learning/phase-16.md#80--when-can-a-send-finish) compares both compiled browser targets.
- Unsupported runtime definitions still fail when private, unused or in a skipped branch. There is no automatic fallback. Use the Rust route for programs outside the subset.
- A first pass maps checked word IDs to Wasm function indices for runtime bodies. The next pass uses that map to emit calls, including forward references to private helpers. Public wrappers follow all internal bodies and supply a caller depth of zero when required. Parameters and temporaries retain checked value IDs as local indices. The module needs no imports or host runtime. Programs without output, storage, strings, image operations or channels omit linear memory. `wasm-encoder` writes it and `wasmparser` validates it against Wasm MVP before publication. The [host suite](../../tests/hosts.py) checks browser behavior against independent integer and trap expectations.

### Phase 6E output

`EMIT`, `CR` and `.` use the same [UTF-8 formatting and 8 KiB limit](repl-contract.md#program-output) on every target. A call to the entry point owns one buffer shared by its nested calls. A failing program publishes no partial text. Commands report errors on stderr and exit unsuccessfully. Browser Wasm traps on invalid scalars, excessive output or other runtime errors.

For native and WASI a successful command with no program text retains the original result line on stdout. With nonempty output, stdout holds exactly the program bytes and stderr receives `result: `, the signed integer and LF. Capture the streams separately and check process status. In the [fixture](../../tests/fixtures/output.kf), `letter` returns 7. Its command prints just `41 0a` in hexadecimal to stdout. The result line is `result: 7`.

Compiled browser modules containing output retain the integer or void return types of their exports. They add two read-only getters and require no imports. Read the bytes after a successful call and before the next program call. Fetch a fresh memory view each time. `ignoreBOM: true` preserves U+FEFF when the program deliberately emits it.

```js
const result = exports.letter()
const pointer = exports.__kf_output_ptr()
const length = exports.__kf_output_len()
const bytes = new Uint8Array(exports.memory.buffer, pointer, length)
const text = new TextDecoder("utf-8", {fatal: true, ignoreBOM: true}).decode(bytes)
// result === 7 and text === "A\n"
```

The module owns the bytes. Copy the view with `slice()` if it must survive another call or memory growth. A silent call or a trap leaves both getters at zero. The next call discards any interrupted write before it starts. Getters never run a program. Instances are independent. Modules without output instructions omit the getters. These functions describe the compiled ABI. The interactive playground uses the `output` field of its session reply.

## Acceptance cases

Use the two complete programs above on all hosts. For the fragments below, check an initially empty stack and compare the exact resulting stack or first error. Run valid fragments inside matching definitions.

| Fragment | Expected outcome |
| --- | --- |
| `0 IF 1 0 / ELSE 7 THEN` | 7, division skipped |
| `2 IF 11 ELSE 22 THEN` | 11, a noncanonical flag is true |
| `1 IF 2 THEN` | Unequal heights at `THEN` |
| `sample 0 IF dup drop THEN` | Illegal owner copy at `dup` |
| `sample 1 IF & ELSE & THEN width` | Incompatible loans at `THEN`, citing the first arm’s `&` |
| `2147483647 1 +` | One integer, −2147483648 |
| `1 +` | Underflow at `+` |
| `1 "x" +` | Expected integer at `+`, found literal text |
| `: bad ( i32 -- i32 ) dup ;` | Two outputs at `;` where one was declared |
| `"a" string dup` | Non-copyable owner at `dup` |
| `"a" string clone drop drop` | Empty stack, two independent owners destroyed |
| `"a" string & swap drop` | Destruction blocked at `drop`, citing `&` |
| `"a" string & swap &mut` | Exclusive loan blocked at `&mut` |
| `"a" string &mut swap &` | Shared loan blocked at `&` |
| `"a" string & swap & drop drop` | Destruction still blocked by the first shared loan |
| `"a" string & swap & drop swap drop &mut drop drop` | Empty stack, exclusive borrow succeeds after both shared loans end |
| `"é" string & len swap drop` | One integer, 2 UTF-8 bytes |
