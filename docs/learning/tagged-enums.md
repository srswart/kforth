# Handle a typed result

Try **Handle a typed result** in the [live learning path](foundations.md), or run the [decimal example](../../examples/decimal-result.kf) from a checkout.

```sh
cargo run --locked -- test examples/decimal-result.kf --stdlib text
cargo run --locked -- test docs/learning/tagged-reply.kf
```

A Forth parser can return a number and a flag. A caller then has to remember when the number is meaningful. In knotforth a named enum lets a word leave one stack item whose variant determines the type of its payload.

```forth
enum: Reply Count ( i32 ) Empty ( ) ;
: count-or ( i32 Reply -- i32 )
    MATCH
        WHEN Reply.Count nip
        WHEN Reply.Empty
    ENDMATCH ;
```

Predict the results of `99 0 Reply.Count count-or` and `99 Reply.Empty count-or`. Which instruction consumes the fallback? Define the two words in the REPL and try removing the empty arm. [Answers and trace](tagged-enum-answers.md)

## What the checker knows

A declaration introduces a type and a constructor word for each variant. Each constructor takes zero or one payload. Use an earlier record for a payload with multiple fields. Supported payloads include integers, owned strings, buffers, images, and earlier records or enums. Borrowed fields, collection payloads, and recursive declarations are outside the pilot. Declarations and matches allow up to 32 alternatives.

`MATCH` takes the top enum. Write one `WHEN Type.Variant` for each possible variant in any order. The checker supplies the corresponding payload to each arm and checks the types on both stacks and the identity of live loans at the join. At runtime exactly one arm executes. A type that can hold an owner is move-only even while its empty variant is active. Matching moves that payload out once. The REPL displays the active variant and supports `see Reply.Count`.

## A real caller

With `--stdlib text` and `use: Text`, `parse-decimal-result` consumes a Buffer. A sign may precede one or more ASCII digits. Bad syntax anywhere takes precedence over overflow. The library accumulates the magnitude negatively so the signed lower bound fits. Both API forms use that parser. The older `parse-decimal` still returns a `ParsedDecimal` record.

| Input | Active result |
| --- | --- |
| `"0"` | `DecimalResult.Ok(0)` |
| `"12x"` | `DecimalResult.Err(DecimalError.InvalidSyntax)` |
| `"2147483648"` | `DecimalResult.Err(DecimalError.OutOfRange)` |

Change the overflow reply in `examples/decimal-result.kf` from 2 to 1. Predict which assertions fail. Then remove that arm entirely and compare the diagnostic.

## Target boundary

The interpreter, REPL, Rust-emitted targets and native-direct implement consuming matches with owned payloads. Direct Wasm supports copyable enums, including both decimal types. A module declaring an enum with an owned payload receives a compile diagnostic on that target. Export ordinary host-facing words that consume or construct an enum internally. The public host ABI, worker wire format and integer-tuple law generator have no enum representation in this pilot.
