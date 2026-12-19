# Which commands need Rust?

Start with an [installed CLI](../../README.md#install) in a writable folder. Save this definition as `answer.kf`.

```forth
: main ( -- i32 ) 3 4 + dup * ;
```

Predict the final stack. In `kforth repl` enter the definition, then `main`, then `exit`. Now run `kforth check answer.kf`. Which command actually evaluated the multiplication?

<details>
<summary>Compare the results</summary>

The literals leave `[ 3, 4 ]`. Addition produces `[ 7 ]`, `dup` makes `[ 7, 7 ]`, then multiplication gives `[ 49 ]`. Only the REPL ran the word. The checker verified that the declared result was one integer. Both run inside the installed executable.

</details>

## Find the boundary

Change `dup` to `drop` and try `kforth build answer.kf`. Restore `dup`, try the same command and run the printed path. At which step would a missing Cargo first matter?

<details>
<summary>Trace the two paths</summary>

The invalid word reaches `*` with an empty stack. The [driver](../../src/driver/mod.rs) rejects the definition before it can ask for a build. With `dup` restored, the [build driver](../../src/driver/build/mod.rs) emits a Rust package and starts Cargo. The resulting native executable prints `49`.

The [installer test](../../tests/installer.py) hides tools from the search path, runs the REPL and checker, and observes the Cargo error for a valid build. It restores the search path and compiles a second program with an independent expected result of 42.

</details>

See the [five questions about installation](../../arrive/systems/081-freecast-core/advances/ADV-CORE-011.md#check-for-understanding).
