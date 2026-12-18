# kforth v0.3 prototype contract

The [math](../../examples/math.kf) and [text](../../examples/text.kf) programs below are acceptance fixtures for the [solution intent](../solution-intent.md). The [host suite](../../tests/hosts.py) runs both on all three targets.

The [image contract](image-resources.md) adds the image example, six image words and their release notes. The [REPL contract](repl-contract.md) describes interactive expressions.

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

One UTF-8 file contains definitions of the form `[export] : name ( inputs -- outputs ) body ;`. Use whitespace-separated tokens, case-sensitive ASCII names matching `[A-Za-z_][A-Za-z0-9_]*`, signed decimal i32 literals and double-quoted, single-line UTF-8 strings without escapes. Reject malformed literals, duplicate or reserved names, unknown words and calls to later definitions or self. The host entry name `main` is reserved for a private `( -- i32 )` definition. Library-only files may omit it.

User signatures permit `i32`, `String` and `Image`, with zero or one output. Exported inputs and outputs must be `i32` when present. The literal type `str` denotes static text. Reference types occur only in built-in effects. The letters below denote types in the table, with each occurrence of a letter representing the same type. `R` denotes an owned `String` or `Image`.

| Word | Consumed → produced | Rule |
| --- | --- | --- |
| `+`, `*` | `i32 i32 → i32` | Wrap in 32 bits in every build profile. |
| `dup` | `T → T T` | Copy only integers and static text. |
| `swap` | `A B → B A` | Reorder any two entries, including a borrowed owner. |
| `drop` | `T →` | Discard a scalar, end a reference or destroy an unborrowed owner. |
| `string` | `str → String` | Allocate an owned UTF-8 string. |
| `clone` | `R → R R` | Keep the unborrowed original and produce an independent copy. |
| `append` | `String str → String` | Move the owner in, append the literal and return ownership. |
| `&` | `R → R &R` | Retain the owner and add a shared loan unless exclusively borrowed. |
| `&mut` | `R → R &mut R` | Retain the owner and add a loan only if no other loan exists. |
| `push` | `&mut String str →` | Append through the exclusive reference and end the loan. |
| `len` | `&String → i32` | Return UTF-8 byte length and end the loan. Trap if it exceeds i32 range. |

Only shuffling, taking further compatible shared loans and using existing references are allowed on a borrowed resource. Returning a reference or leaving an extra value on the stack is an error. Each failure should identify the file, line, column, offending token and reason. For a loan conflict also identify the active borrow site.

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

`check` runs through semantic checking without Cargo. `build` defaults to native and accepts explicit `native`, `wasm` or `wasi`. Use separate output directories by input and target under `target/kforth/`. Print the final artifact path on success. Report failures on stderr with a nonzero exit code and never return a stale artifact.

| Target | Cargo output | Execution oracle |
| --- | --- | --- |
| Native host | Binary for the default Rust target | Run it. Require exit 0 and stdout `49` followed by a newline. |
| Browser | `wasm32-unknown-unknown` cdylib | Instantiate bytes in a browser with no imports. Require `exports.square(12) === 144` and `exports.calculate(3, 4) === 49`. |
| WASI Preview 1 | `wasm32-wasip1` command | Run with Wasmtime. Require exit 0 and the same stdout as native. |

Generate an entry wrapper calling the internal `main` for both command targets. Require at least one explicit export for the browser. Keep implementation symbols separate from exported names and diagnose collisions with generated or runtime symbols. For text, expect `4` plus newline on the command targets and `exports.message_size() === 4` in the browser.

## Acceptance cases

Use the two complete programs above on all hosts. For the fragments below, check an initially empty stack and compare the exact resulting stack or first error. Run valid fragments inside matching definitions.

| Fragment | Expected outcome |
| --- | --- |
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
