# Phase 5 · Live image editing with Rust bindings

**knotforth v0.3** · [Project brief](../project-brief.md) · [Session rules](repl-contract.md) · [ARRIVE plan](../../arrive/implementation-plan.yaml)

Can someone on a phone apply a Rust filter to an image, define another filter at the prompt and recover from a mistake without losing the picture? Phase 5 tests this with one owned resource, six words and a canvas. The [playground](../development.md#try-an-image) works as a static site or a single offline HTML file.

## The demonstration

Choose **Examples → Image studio** and press **Run**. The editor creates an owned sample with four colored quadrants. The stack inspector shows `Image(256×256, RGBA8)` and the canvas shows the image.

```forth
: negative ( Image -- Image )
    &mut invert ;

sample
```

Continue in the console. Each row is a separate submission. The rightmost item is on top. The labels `original` and `copy` distinguish two owners in this trace.

| Input | Committed stack | Visible result |
| --- | --- | --- |
| `grayscale` | `[ Image ]` | Four gray quadrants |
| `& 0 0 red` | `[ Image, 77 ]` | The picture stays visible under a scalar |
| `drop negative` | `[ Image ]` | Inverted gray quadrants, upper left now 178 |
| `dup` | `[ Image ]` | Checker explains why an owner requires `clone` |
| `&mut invert & -1 0 red` | `[ Image ]` | Read fails after a write. The preview and stored pixels stay at 178 in the upper left |
| `& 0 0 red` | `[ Image, 178 ]` | The previous result is still usable |
| `drop clone negative` | `[ original, copy ]` | The independent copy has upper-left value 77 |
| `drop` | `[ original ]` | The original is visible again with value 178 |

Now enter `: print_style ( Image -- Image ) grayscale negative ;`. Choose a local PNG or JPEG and enter `print_style` in the console. The same session processes the new image locally without a rebuild or reload. **Run** retains its existing fresh-session behavior, so use the console to keep a selected image.

## Language contract

The image words use existing postfix syntax. `Image` is a new private signature type. The table represents six reviewed Rust operations.

| Word | Stack effect | Meaning |
| --- | --- | --- |
| `sample` | `( -- Image )` | Allocate a deterministic, opaque 256 × 256 test image |
| `grayscale` | `( Image -- Image )` | Move the owner through a filter and return the transformed image |
| `invert` | `( &mut Image -- )` | Replace each RGB channel with 255 minus its value and end the exclusive loan |
| `width` | `( &Image -- i32 )` | Read the width and end this shared loan |
| `height` | `( &Image -- i32 )` | Read the height and end this shared loan |
| `red` | `( &Image i32 i32 -- i32 )` | Read the red byte at zero-based x, y from the top left and end this shared loan |

- Use tightly packed, row-major RGBA8 with straight alpha. Both filters preserve alpha. For gray use `(77*R + 150*G + 29*B + 128) >> 8` in widened unsigned arithmetic and write the result to all three color channels. The four equal quadrants in reading order are pure red, green, blue and white. Their expected gray values are 77, 149, 29 and 255.
- Reuse `&`, `&mut`, `swap`, `clone` and `drop`. A reference records its resource type and access mode. Multiple shared loans can coexist. A live loan blocks moving, cloning or destroying the owner. References stay within their word or submission. `dup` still copies only integers and static text.
- **v0.3 compatibility.** The names `Image`, `sample`, `grayscale`, `invert`, `width`, `height` and `red` are now reserved. Rename existing words that use them. The compiler keeps the existing single-output rule, scalar export boundary and private `main ( -- i32 )`.
- Reject a negative or out-of-bounds coordinate before indexing. A REPL reports a recoverable evaluation error. A compiled command exits unsuccessfully or a Wasm call traps, following the current checked-length precedent. A result type is deferred.

## Ownership and host boundary

| Boundary | Implementation |
| --- | --- |
| Rust library | A small local crate in `crates/kforth-image/` owns validated dimensions, pixels and algorithms. A static table in `src/bindings/` ties typed effects and documentation to reviewed operations. No arbitrary imports or user-supplied Rust. |
| Checking | Extend [types](../../src/syntax/mod.rs) and [loan tracking](../../src/checker/loans.rs) beyond String. Preserve value IDs across shuffles and use fresh IDs for move results. Generate dictionary help from the same binding descriptions used for checking. |
| Execution | The [interpreter](../../src/runtime/mod.rs) calls the local crate. The [Rust emitter](../../src/backend/mod.rs) embeds the same trusted, dependency-free library source as a private module only for image programs. Generated packages remain self-contained and build offline. |
| Session | A successful host import pushes a new owner. During evaluation, use copy-on-write for the rollback snapshot. Explicit `clone` always produces independent pixels. Rejecting a candidate discards its new definitions and pixels. Releasing the last owner frees its backing storage once snapshots are gone. |
| Wasm bridge | Extend [the session adapter](../../src/web/mod.rs) and [engine](../../web/engine.js) with bounded binary `pushImage(width, height, rgba)` and `preview()`. Return a copied pixel buffer or no image. Reacquire memory views after calls that can grow Wasm memory. Keep summaries in JSON and all raw pointers outside knotforth. |
| Browser | Draw the highest committed image on the stack. A higher scalar leaves the image visible. Drop reveals the previous image. Clear, reset and successful runs without images blank the canvas. Never draw tentative pixels. |

An automatic preview makes the canvas a view of session state. A direct draw during execution would need a way to undo that side effect. The only file access comes from an explicit browser selection. The host decodes locally, normalizes orientation and supplies RGBA bytes. A program cannot open a path or URL. The host adapter is trusted. This experiment does not establish a general capability sandbox.

### Limits

- Accept PNG and JPEG files up to 8 MiB. Check format and dimensions before full decode, cap the decoded source at 16 megapixels, and scale down proportionally to fit 1,024 × 1,024. Show the actual working size. Reject malformed, empty or unsupported input without disturbing the session. Release decode resources and ignore stale results after another selection, reset or session change.
- Validate each working dimension in `1..=1024` and require exactly `width × height × 4` bytes using checked arithmetic before allocating in Rust. A full working image is 4 MiB. Reject host pushes while a definition is pending. A successful push respects the normal stack limit.
- Start with 8 MiB of committed image data per session and 16 MiB of image work per submission. Charge the full pixel-buffer size for each creation, import, deep copy, snapshot detachment or whole-image filter pass before performing it. Constant-time reads still consume an instruction. Retain the [existing text and execution limits](repl-contract.md#execution-and-rollback).
- These are trial budgets. The browser decoder, canvas, JS copies and previous snapshots also use memory. Measure these separately where possible. Do not infer peak browser memory from the retained-pixel cap.

## Cross-host acceptance

The same source must run as a native binary, a WASI command, a compiled browser export, a terminal REPL definition followed by `main`, and a browser editor program. The [image probe](../../examples/image.kf) runs on all five paths.

```forth
: negative ( Image -- Image )
    &mut invert ;

export : image_probe ( -- i32 )
    sample grayscale negative
    & 0 0 red swap drop ;

: main ( -- i32 )
    image_probe ;
```

The red quadrant starts at (255, 0, 0, 255). Its gray value is 77. Inversion gives **178**. The final `swap drop` destroys the image and leaves that integer. Test the actual canvas separately using opaque pixels. Compare raw bytes for non-opaque alpha because canvas conversion can round colors.

| Case | Required observation |
| --- | --- |
| `sample & swap drop` and `sample &mut swap &` | Reject before execution. Report the blocked operation and original borrow site. |
| `sample & swap & drop drop` | The first loan still blocks destruction. Releasing both permits a later mutation. |
| `sample & len`, `"x" string &mut invert`, `sample &` | Reject wrong resource types and an escaping loan. Existing String tests keep passing. |
| `: fresh ( -- i32 ) 1 ; &mut invert & -1 0 red` with a saved image | After the failure, `fresh` is unknown. Compare the previous dictionary, stack, raw pixels and canvas. |
| Two maximum-size owners followed by `clone` | Reject the third retained image. Dropping one allows another clone. Repeat and verify released storage is reusable. |
| Bad dimensions, truncated buffer, cancelled picker or late decode | Preserve the latest successful session. Never send local image bytes over the network. |
| Independent connections and offline HTML | No cross-session pixels. Show the sample and run both filters on desktop and phone-sized touch layouts. |

## Delivery order

| Milestone | Advances | Success criterion |
| --- | --- | --- |
| Bind and check | [Library](../../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-001.md) → [Typed loans](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-005.md) | The checker distinguishes string and image loans and rejects invalid use before calling a filter. |
| Edit interactively | [Runtime](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-002.md) → [Session](../../arrive/systems/081-freecast-core/advances/ADV-REPL-003.md) | The terminal demonstration survives a failed edit. |
| Compile the same pipeline | [Backend](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-002.md) after typed loans | The probe returns 178 on all three compiled targets. The generated package builds offline. |
| Show the result | [Pixel transfer](../../arrive/systems/081-freecast-core/advances/ADV-WEB-003.md) → [Playground](../../arrive/systems/081-freecast-core/advances/ADV-WEB-004.md) after the session | Import a local image or start from the sample, edit from a phone and recover from mistakes. |
| Verify and review | [Host suite](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-003.md) after both paths | Compare five results against the independent answer, prove a wrong result fails and keep the v0.2 suites green. |

## Local trial results

Two local runs used x86-64 Linux, rustc 1.100.1, Wasmtime 36.0.6 and headless Chromium 156.0.8078.79. Run `python3 tests/hosts.py` and `python3 tests/browser.py` after [host setup](../development.md#test-all-three-hosts). The native executable, browser export, WASI command and both REPLs returned **178**. The browser export had no imports. A control run with 177 as the expected byte failed with 178 as the actual value.

- A bad read after inversion failed in the compiled targets and rolled back the REPL stack, bytes, dictionary and canvas. The tests compare raw alpha independently of canvas color conversion.
- The picker scaled 2048×10 PNG and JPEG fixtures to 1024×5. A JPEG tagged for 90° rotation produced 5×1024. The browser reported zero requests during the picker test. Offline HTML ran on desktop and a 390×844 touch layout. These were Chromium runs on Linux. Physical phone pickers, speed and memory remain unverified.
- The release engine grew from [185,785 bytes](../../arrive/evidence/ADV-WEB-001.json) to **209,542 bytes**. With `gzip -9 -n` the sizes were 72,462 and **79,887 bytes**. The static server must enable compression to realize that saving.

The [edit trial](../../tests/browser.py) warmed up with five inversions per size and recorded the median of the next 20 with `performance.now()`. It timed a synchronous `&mut invert` submission, the independent preview copy and `putImageData` into a detached canvas. File decoding, rendering the inspector and screen presentation were outside the interval.

| Working size | Run 1 | Run 2 |
| --- | ---: | ---: |
| 256×256 sample | 0.30 ms | 0.20 ms |
| 1024×1024 synthetic image | 7.25 ms | 3.90 ms |

Across 20 full-size import, clone, rejected extra clone, invert, drop and clear cycles per run, Wasm memory capacity stayed at 14,942,208 bytes after each clear. Every cycle exposed the original after drop and no preview after clear. A [Rust weak-reference test](../../src/runtime/tests.rs) checked last-owner release. Capacity includes reusable space. It cannot measure peak browser memory. A full-size JS preview alone uses 4 MiB and the canvas and decoder have separate costs.

Keep the 8 MiB retention and 16 MiB work limits for this prototype. Two full-size owners allow a before-and-after comparison. A third requires dropping one. The results support reusing the binding pattern for another portable, dependency-free resource. Measure input latency and memory on physical phones before raising limits or moving the session into a worker.

General crate loading, WIT component imports, GPU buffers, undo history, image export, arbitrary file access and a larger filter library remain outside this phase.
