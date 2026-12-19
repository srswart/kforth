# Lessons 55–58 · Browser interaction in kforth v0.12.0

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
