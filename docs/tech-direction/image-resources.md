# Phase 5 · Live image editing with Rust bindings

**Planned for kforth v0.3** · [Project brief](../project-brief.md) · [Session rules](repl-contract.md) · [ARRIVE plan](../../arrive/implementation-plan.yaml)

Can someone on a phone apply a Rust filter to an image, define another filter at the prompt and recover from a mistake without losing the picture? Phase 5 tests this with one owned resource, six words and a canvas. The examples below describe proposed behavior. The current v0.2 playground still supports integers and text.

## The demonstration

Open the image starter and press **Run**. The editor creates an owned sample with four colored quadrants. The stack inspector shows `Image(256×256, RGBA8)` and the canvas shows the image.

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

The proposed words use existing postfix syntax. `Image` is a new private signature type. The table represents six reviewed Rust operations.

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
- The names in the table and `Image` become reserved. Flag collisions in the release notes. Keep the existing single-output rule, scalar export boundary and private `main ( -- i32 )`.
- Reject a negative or out-of-bounds coordinate before indexing. A REPL reports a recoverable evaluation error. A compiled command exits unsuccessfully or a Wasm call traps, following the current checked-length precedent. A result type is deferred.

## Ownership and host boundary

| Boundary | Proposed implementation |
| --- | --- |
| Rust library | A small local crate in `crates/kforth-image/` owns validated dimensions, pixels and algorithms. A static table in `src/bindings/` ties typed effects and documentation to reviewed operations. No arbitrary imports or user-supplied Rust. |
| Checking | Extend [types](../../src/syntax/mod.rs) and [loan tracking](../../src/checker/loans.rs) beyond String. Preserve value IDs across shuffles and use fresh IDs for move results. Generate dictionary help from the same binding descriptions used for checking. |
| Execution | The [interpreter](../../src/runtime/mod.rs) calls the local crate. The [Rust emitter](../../src/backend/mod.rs) embeds the same trusted, dependency-free library source as a private module only for image programs. Generated packages remain self-contained and build offline. |
| Session | A successful host import pushes a new owner. During evaluation, use copy-on-write for the rollback snapshot. Explicit `clone` always produces independent pixels. Rejecting a candidate discards its new definitions and pixels. Releasing the last owner frees its backing storage once snapshots are gone. |
| Wasm bridge | Extend [the session adapter](../../src/web/mod.rs) and [engine](../../web/engine.js) with bounded binary `pushImage(width, height, rgba)` and `preview()`. Return a copied pixel buffer or no image. Reacquire memory views after calls that can grow Wasm memory. Keep summaries in JSON and all raw pointers outside kforth. |
| Browser | Draw the highest committed image on the stack. A higher scalar leaves the image visible. Drop reveals the previous image. Clear, reset and successful runs without images blank the canvas. Never draw tentative pixels. |

An automatic preview makes the canvas a view of session state. A direct draw during execution would need a way to undo that side effect. The only file access comes from an explicit browser selection. The host decodes locally, normalizes orientation and supplies RGBA bytes. A program cannot open a path or URL. The host adapter is trusted. This experiment does not establish a general capability sandbox.

### Proposed limits for the first trial

- Accept PNG and JPEG files up to 8 MiB. Check format and dimensions before full decode, cap the decoded source at 16 megapixels, and scale down proportionally to fit 1,024 × 1,024. Show the actual working size. Reject malformed, empty or unsupported input without disturbing the session. Release decode resources and ignore stale results after another selection, reset or session change.
- Validate each working dimension in `1..=1024` and require exactly `width × height × 4` bytes using checked arithmetic before allocating in Rust. A full working image is 4 MiB. Reject host pushes while a definition is pending. A successful push respects the normal stack limit.
- Start with 8 MiB of committed image data per session and 16 MiB of image work per submission. Charge the full pixel-buffer size for each creation, import, deep copy, snapshot detachment or whole-image filter pass before performing it. Constant-time reads still consume an instruction. Retain the [existing text and execution limits](repl-contract.md#execution-and-rollback).
- These are trial budgets. The browser decoder, canvas, JS copies and previous snapshots also use memory. Measure these separately where possible. Do not infer peak browser memory from the retained-pixel cap.

## Cross-host acceptance

The same source must run as a native binary, a WASI command, a compiled browser export, a terminal REPL definition followed by `main`, and a browser editor program. Use this as the proposed `examples/image.kf`.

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
| Compile the same pipeline | [Backend](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-002.md) after typed loans | The probe returns 178 on all three compiled targets. This work can proceed independently of the REPL. |
| Show the result | [Pixel transfer](../../arrive/systems/081-freecast-core/advances/ADV-WEB-003.md) → [Playground](../../arrive/systems/081-freecast-core/advances/ADV-WEB-004.md) after the session | Import a local image or start from the sample, edit from a phone and recover from mistakes. |
| Verify and review | [Host suite](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-003.md) after both paths | Compare five results against the independent answer, prove a wrong result fails and keep the v0.2 suites green. |

Start with [ADV-BINDINGS-001](../../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-001.md). Write the known-pixel tests first. The first visible milestone is the sample in the terminal, so ownership and rollback can be tested before canvas work begins.

Before extending the model, compare release Wasm bytes with the [v0.2 baseline](../../arrive/evidence/ADV-WEB-001.json). Record the environment, warm-up and median time over 20 edits on the sample and a full-size image. Check repeated import, clone, filter and clear cycles for growth in live buffers. Report device runs separately from desktop emulation. Use those results to adjust budgets and decide whether a second binding or worker execution is warranted.

General crate loading, WIT component imports, GPU buffers, undo history, image export, arbitrary file access and a larger filter library remain outside this phase.
