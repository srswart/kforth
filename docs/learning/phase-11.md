# Lessons 41–44 · Records and generic words in kforth v0.9.0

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
