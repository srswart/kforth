# Lessons 41–44 · Records and generic words in knotforth v0.9.0

Use a fresh REPL for each lesson. The rightmost stack item is on top.

## 41. What does a constructor consume?

```forth
record: Point ( x i32 y i32 ) ;
: digits ( Point -- i32 )
    dup Point.x 10 * swap Point.y + ;
99 3 7 Point digits
```

Predict the whole stack. Then enter `3 7 Point Point.*` and inspect `see Point.y`. Which operation puts two integers back?

<details>
<summary>Trace the two fields</summary>

The constructor packs the top two integers in declaration order. The stack is now `[ 99, Point(3, 7) ]`. Both fields are copyable, so `dup` can duplicate the point. Reading x consumes one copy. After the multiplication and swap the stack is `[ 99, 30, Point(3, 7) ]`. Reading y and adding leaves `[ 99, 37 ]`. The separate `Point.*` probe unpacks both fields and leaves `[ 99, 37, 3, 7 ]`.

Define `record: Size ( w i32 h i32 ) ;`. Try `3 7 Size digits`. Even though its fields have the same layout, a size has a different declared type. The [checker](../../src/checker/records.rs) resolves the constructor and projections by name. Forth code that treats a record as an address plus offsets would lose that distinction.

</details>

## 42. Can you inspect a field without moving the owner?

```forth
record: Label ( tag i32 text String ) ;
7 "hé" string Label
& Label.tag swap Label.text & len nip
```

Try the construction again, then submit `dup` and `& Label.text` separately. Does either failure change the stack?

<details>
<summary>Distinguish a read from a move</summary>

The label owns a string. `& Label.tag` ends a shared loan and returns a copy of 7 above the original label. After `swap`, `Label.text` consumes the label and transfers its string. The final three words read the UTF-8 byte length and discard the string. The result is `[ 7, 3 ]`.

A shared read cannot extract an owned string. Copying the entire record would duplicate ownership too. To keep both fields, move them with `Label.*` instead. Check [the rollback and resource tests](../../tests/records.rs) using `cargo test --frozen --test records`.

</details>

## 43. One word, two concrete types

```forth
record: Label ( text String ) ;
generic: keep ( T -- T ) ;
37 keep
"café" string Label keep
Label.text & len nip +
```

What does each call to `keep` return? Try `see keep` and then submit `"hello" string keep`. Check `see keep` again.

<details>
<summary>Follow a type parameter into the checker</summary>

The first call binds T to `i32`. The second binds it to `Label`. Neither body needs an instruction because the input already occupies the result position. The second call leaves `[ 37, Label("café") ]`. Moving out the string and measuring its five UTF-8 bytes gives `[ 37, 5 ]`. The sum is 42.

The [specializer](../../src/checker/generic.rs) uses the concrete input types to check a private word. A later call with a string adds a third effect to the dictionary detail. The Rust emitter receives only concrete functions. The browser REPL performs the same checks in Wasm without invoking a Rust compiler.

</details>

## 44. Is the final stack effect enough?

```forth
generic: copy-test ( T -- T ) dup drop ;
7 copy-test
```

Predict what happens if you submit `"s" string copy-test` next. Replace the body with an empty one under a fresh name and try again.

<details>
<summary>Check the operation that disappears from the final stack</summary>

The integer version goes from `[ 7 ]` to `[ 7, 7 ]` and back. The string version would need a second owner at `dup`. Dropping it later cannot make the copy legal. The failed submission leaves `[ 7 ]`. `see copy-test` lists only the successful integer effect.

Try `generic: first ( T U -- T ) drop ;` and `4 "s" string first`. U may differ from T. With `( T T -- T )` both inputs must match. See the [specialization tests](../../tests/generics.rs) for the reverse call order, a branch with repeated parameters and the generation limits.

</details>

## Try both features

Select **Examples → Records and generics** in the playground. After running it, enter `see keep`. Then try `"hi" string Label keep` followed by `dup` and recover the string with `Label.text`.

| Program | Inputs | Expected result |
| --- | --- | --- |
| [Records](../../examples/records.kf) | `3 7 pack` and `7 3 pack` | 37 and 73 |
| [Generic words](../../examples/generics.kf) | `37 measure` and `-5 measure` | 42 and 0 |

Try the eight v0.9.0 [practice prompts](practice.jsonl) before opening the [answer key](checks.md#phase-11--v090).
