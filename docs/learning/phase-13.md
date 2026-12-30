# Lessons 55–58 · Browser interaction in knotforth v0.12.0

Start each lesson in a fresh browser editor. Use **Run** for a whole program and the console to inspect a live session. The rightmost value is on top.

## 55 · A word that runs later

```forth
0 variable count
: tick ( i32 -- )
    count @ + dup count !
    ui-label text! ;

0 ui-label text!
ui-button ' tick on-click
```

A Forth execution token names a word. `execute` calls it now. `on-click` saves it for later. The checker sees `[Button, xt(i32 --)]` at registration. Both items disappear. The first click supplies 1. Reading count gives `[1, 0]`, adding gives `[1]` and `dup count !` stores 1 while retaining one copy. `ui-label` pushes a handle and `text!` consumes the pair. The callback leaves the original stack intact.

**Exercise.** Activate the button twice, enter `count @`, then change `tick` to `: tick ( i32 -- i32 ) 1+ ;` and run the edited program. Which handler receives the next click?

<details><summary>Answer and evidence</summary>

Both the cell and the label reach 2. The new effect leaves an extra value, so the checker rejects registration. The last successful program still owns the button. One more click brings the label to 3 while the earlier stack snapshot remains 2. See `cargo test --test ui registration_checks` and [the offline control test](../../tests/controls.py).

</details>

## 56 · What crosses the worker boundary?

```forth
0 variable count
: wrap ( i32 -- i32 )
    100 mod ;

: add-one ( i32 -- )
    count @ +
    ' wrap spawn join
    dup count !
    ui-label text! ;

"Add 1" ui-button text!
0 ui-label text!
ui-button ' add-one on-click
```

This is the **Click counter** example. If the cell holds 99, a click supplies 1. The parent adds those values and sends `[100]` to `wrap`. The worker computes `[0]`. The parent joins, stores 0 and stages the label. Only a successful submission publishes either change. A worker cannot acquire a host handle, even through another word.

**Exercise.** Enter `99 count !`, click once and inspect `count @`. Then insert `dup ui-label text!` before `100 mod` in `wrap`. Can the checker detect a problem before you click?

<details><summary>Answer and evidence</summary>

The first click wraps to zero. The edit preserves the arithmetic stack effect, but now the worker needs a page element. The checker rejects the worker when the program is checked. Keep the text update after `join`. Run `python3 web/build.py` and `python3 tests/controls.py`. The test holds an actual reply, resets and delivers the old callback and reply after a new Run.

</details>

## 57 · From two coordinates to one cell

```forth
: cell-id ( i32 i32 -- i32 ) 24 * + ;
: column ( i32 -- i32 ) 24 mod ;
: row ( i32 -- i32 ) 24 / ;
3 7 cell-id dup column over row
```

Predict the stack first. Each row has 24 columns, numbered from zero. In `[3,7]` the row is on top. `24 *` gives `[3,168]`. Addition produces 171. The remainder after dividing by 24 gives column 3. `over` retrieves another copy of 171, so division returns row 7. The stack is `[171,3,7]`. A Forth effect with two integer inputs cannot tell a row from a column. The checker can accept an accidental swap.

**Exercise.** Swap the inputs to `7 3`. Then try `23 11`. How can you check the calculation without a browser?

<details><summary>Answer and evidence</summary>

The results are `[79,7,3]` and `[287,23,11]`. Run `cargo run --locked -- repl --lib examples/grid.kf`. Enter `use: Grid`, then use the expression above with each pair. Clear the stack between trials. The [portable caller](../../examples/position.kf) and **Moving marker** share this [library](../../examples/grid.kf). [Host tests](../../tests/hosts.py) also verify that the cell after 287 is 0.

</details>

## 58 · A whole frame or none

```forth
3 variable n
: place ( i32 i32 -- )
    dup n !
    dup ui-label text!
    ui-canvas marker! ;

3 ui-label text!
0 3 ui-canvas marker!
ui-canvas ' place on-point
```

Tap column 3, row 7 or enter `3 7 place`. The first `dup` copies the row. `n !` stores the copy, leaving `[3,7]`. The next copy becomes the text “7”. The final three values are `[3,7,Canvas]`. The interpreter validates the coordinates and saves a tentative point. The browser draws the marker after the whole submission succeeds.

**Exercise.** Enter `24 5 place`, then `n @`. Which number appears on the stack? Which point is lit? Try `23 5 place` next.

<details><summary>Answer and evidence</summary>

The first call passes type checking. Column 24 is outside the grid, so the label and cell remain 7 and only (3, 7) is lit. The valid call sets both to 5 and lights (23, 5). The earlier 7 on the console stack is still there. Run `cargo test --test ui failed_pointer_events` and `python3 tests/controls.py` after building the playground. The tests also attempt a valid draw immediately before a failed one in the same handler.

</details>

Try the eight v0.12.0 [practice prompts](practice.jsonl) before reading the [answers](checks.md#phase-13--v0120). Follow each event through the [browser contract](../tech-direction/browser-controls.md) and compare the questions for [controls](../../arrive/systems/081-freecast-core/advances/ADV-WEB-012.md#check-for-understanding) and [graphics](../../arrive/systems/081-freecast-core/advances/ADV-WEB-013.md#check-for-understanding).
