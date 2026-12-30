# Browser controls and events

[Phase 13](../roadmap.md#phase-13) · knotforth v0.12.0 · [Lessons 55–58](../learning/phase-13.md)

In the [playground](../development.md#browser-playground), choose **Examples → Moving marker** and press **Run**. Select a cell, press **Next cell**, then enter `count @`. The label and the new stack value should agree. Move again and the stack keeps the previous reading. A stack value is a snapshot.

## Words

| Word | Stack effect | Meaning |
| --- | --- | --- |
| `ui-button` | `( -- Button )` | Get the live view's button. |
| `ui-label` | `( -- Label )` | Get its text output. |
| `ui-canvas` | `( -- Canvas )` | Get its 24-column, 12-row surface. |
| `text!` | `( value element -- )` | Write an integer, string literal or owned string as plain text on a Button or Label. |
| `marker!` | `( x y Canvas -- )` | Move the single marker. The top left is (0, 0). The bottom right is (23, 11). |
| `on-click` | `( Button xt -- )` | Bind a word with effect `( i32 -- )`. Each activation supplies 1. |
| `on-point` | `( Canvas xt -- )` | Bind a word with effect `( i32 i32 -- )`. A click or tap supplies column then row. With the grid focused, arrow keys select an adjacent cell. |

The three handle names describe internal stack types. A program can rearrange or duplicate a handle within its frame. Leaving one on the stack, putting one in a record or sending one through a channel fails checking. There is no general DOM selector, HTML setter, script execution or ambient access to other pages. The host chooses which of the three controls exist. Each lookup checks availability. The [checker](../../src/checker/mod.rs) also rules out UI access at compile time and inside workers, including indirect calls.

### A minimal program

```forth
: move ( i32 i32 -- )
    2dup 24 * + ui-label text!
    ui-canvas marker! ;

ui-canvas ' move on-point
3 7 move
```

The label starts at 171. Try `7 3 move` for 79. The effect of `move` stays the same. This is why tests must check numbers and actual pixels independently. The [full example](../../examples/marker.kf) uses [Grid](../../examples/grid.kf) and also starts a worker for the button's wrap calculation. Choose the example from the menu to load its library automatically. If opening the file by hand, add `grid.kf` under **Libraries**.

## Following one event

1. [The page](../../web/controls.js) maps client coordinates into the canvas backing grid using the displayed rectangle. It takes the floor on each axis and ignores positions outside the rectangle. The Wasm reply supplies the grid size. CSS controls how large it appears.
2. [The engine](../../web/engine.js) sends a fixed `click` message or a JSON pair such as `[3,7]`. The [Wasm adapter](../../src/web/mod.rs) accepts exactly two signed integers for a point. The session checks the bounds again. Event data never becomes program text.
3. [The session](../../src/repl/mod.rs) appends the data and a previously checked execution token to the current stack. It executes the bound dictionary entry. Replacing a binding requires another registration. A name that later shadows the original has no effect. The callback consumes exactly its arguments.
4. [The interpreter](../../src/runtime/mod.rs) works on a candidate stack, storage and [view](../../src/bindings/ui.rs). Several writes to one control leave its last value. The first error cancels the submission, including registrations, output and earlier valid draws. The browser renders only a successful snapshot. A handler may emit console output.
5. In the button example the parent reads `count`, adds the event value and sends one integer to `wrap`. [Worker resumption](safe-concurrency.md#browser-resumption) can replay the candidate. The DOM stays on the page thread. The cooperative fallback follows the same rules.

## Limits and lifetime

Each submission or callback has the usual [session limits](repl-contract.md), plus 64 control operations counting writes and registrations together. Each text write accepts up to 256 UTF-8 bytes. The page drains events in order. It can retain 32 more activations while one is running. Overflow reports an error and rejects that activation. During a separate editor or prompt worker request, the panel is inactive.

`clear` leaves handlers, storage and the view intact. Reset and successful editor runs retire the old listeners and queued events. Reset cancels pending workers and clears the drawing. A failed editor run leaves the old program usable. Leaving the page detaches its listeners. A restored page reconnects to the committed view.

## Portability and checks

Only the interactive browser supplies these controls. The terminal reports unavailable controls. Compiling a program with UI instructions for native, WASI or standalone Wasm reports the missing interactive host. The numeric module is ordinary portable knotforth. To reproduce the check from the repository root, run the following with the [development prerequisites](../development.md).

```sh
cargo test --test ui
cargo run --locked -- check examples/position.kf --lib examples/grid.kf
program=$(cargo run --quiet --locked -- build examples/position.kf --target wasi --lib examples/grid.kf)
wasmtime "$program"
python3 web/build.py
python3 tests/controls.py
```

The WASI command prints 171. [Host checks](../../tests/hosts.py) compare native, WASI and browser Wasm. [Browser checks](../../tests/browser.py) also compare both REPLs. [Control checks](../../tests/controls.py) exercise real callbacks, pixel reads, simulated touch and delayed worker replies in offline Chromium.
