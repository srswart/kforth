# Which word ran on the Mac?

Predict the two results in this program. Both branches choose a word with the same checked effect. The two fields also have the same width. Which mistakes can the checker catch here, and which ones need a test?

```forth
record: Pair ( left i32 right i32 ) ;
: digits ( Pair -- i32 ) Pair.* swap 10 * + ;
: reverse ( Pair -- Pair ) Pair.* swap Pair ;
: keep-pair ( Pair -- Pair ) ;
: route ( i32 -- i32 )
    >r 3 7 Pair r> IF ' reverse ELSE ' keep-pair THEN execute digits ;
test: choices T{ 1 route -> 73 }T T{ 0 route -> 37 }T ;
: main ( -- i32 ) 1 route ;
```

Save it as `/tmp/route.kf`. Build the compiler from the checkout, then try the commands below on Apple Silicon.

```sh
cargo build --locked
target/debug/kforth test /tmp/route.kf --target arm64-macos-direct
exe=$(target/debug/kforth build /tmp/route.kf --target arm64-macos-direct) && "$exe"
```

1. Write down the stack after `Pair`, after `execute` and after `digits` for each flag. Replace only the false branch’s quotation with `' reverse` and rerun the test. Why does the command still print the same number?
2. The frontend specializes a generic before native lowering. Predict what a shared projection can read from a record containing an owned string. What happens to the other fields when an owned projection consumes the record?
3. Run the following fixtures. Compare the grayscale value at (128,127) with (127,128). For the workers squaring 10 and 20, predict the result of subtracting the second submission’s square from the first in either completion order.
4. Predict what a caller sees if a word emits a letter, then fails its postcondition. How would a rejected `assume{` draw differ from that observation?

```sh
python3 tests/arm64_macos/parity.py --target arm64-macos-direct direct-records direct-bindings direct-tasks
target/debug/kforth test examples/contracts.kf --target arm64-macos-direct --seed 42
```

The compile-time check constrains which functions may be called with a pair. At runtime a token selects among those functions. A knotforth token is a checked ID. Traditional Forth systems can expose an execution token in a machine-dependent representation. Here the generated command resolves the ID to native code only at the checked call site.

[Worked stack trace and answers](arm64-parity-answers.md) · [Fixture results](../evaluations/arm64-parity.md)
