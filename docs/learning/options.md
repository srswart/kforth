# Can a key hold zero and still be present?

A scoreboard uses zero for a player who has joined but has yet to score. A lookup should distinguish that player from someone who has never joined. In knotforth, `IntMap.find` returns one stack value of type `?i32`. The caller chooses what absence means.

```forth
generic: value-or ( T ?T -- T )
    MATCH WHEN Some nip WHEN None ENDMATCH ;
```

Trace `99 0 some value-or`. Before the match the stack holds `99 Some(0)`. The match consumes the option. The `Some` arm starts with `99 0`, and `nip` removes 99. Now try `99 ?i32.None value-or`. The `None` arm starts with just 99. Both arms finish with one integer. A flag computed from the truth of the stored integer would send zero down the wrong path.

## What the checker knows

`some` infers its payload type from the stack. To construct an empty option, spell out the payload type, as in `?i32.None` or `?String.None`. The type names ignore case. In a generic word, an input binds `T` and the same binding applies to every `T` and `?T` in its signature. In a word body an ordinary word named `?string` still works.

`MATCH` consumes the option. Each alternative appears exactly once, and both arms must agree on the resulting data stack, return stack and loans. A present String moves into its arm. Even an empty `?String` has a move-only type. The type of `?i32` allows a copy. An option cannot store a loan.

## Try it

From the repository root, run the ten assertions and start a REPL.

```sh
cargo run --locked -- test docs/learning/options.kf --stdlib maps
cargo run --locked -- repl --stdlib maps
```

1. Enter `use: Maps` and `"red" string 0 one-entry`. Try `& "red" string IntMap.find`, then `drop & "blue" string IntMap.find`. Predict the map and the option after each command.
2. In the [exercise source](options.kf), replace `WHEN Some nip` with `WHEN Some drop`. Which assertion first detects the change? What would removing the entire arm do?
3. After `clear`, try `"" string some dup`. Recover the byte count with a match. Choose a different answer for an absent String.
4. Trace [tally](../../stdlib/maps.kf) with a key whose count is zero, then with a key that is absent. Count the key searches, and identify which operation can mutate the map.
5. Predict all three results of searching a map whose values already have type `?i32`. Check your prediction with `cargo run --locked -- test tests/options/aggregates.kf`.

[Worked answers and implementation pointers](option-answers.md)
