# From a knotforth core module to an HTTP component

**Stage 1 approved and implemented on both Wasm targets.** The [downstream request](../kforth-extension-prompt.md) comes from the bowling service in `083-wasm-test`. The immediate deliverable is a callable byte transformation. The last deliverable is a knotforth-only service answering real wasmCloud requests. This is an application compiler workstream independent of the synthesis roadmap.

## Baseline before owned exports

At the baseline the [signature checker](../../src/checker/mod.rs) rejected every exported input or result other than `i32`. Internally, typed words already move or borrow owners. The Rust backend’s [emit_export](../../src/backend/mod.rs) generates an external function around an internal word and, for managed state, commits a checked snapshot on success. Generated Rust uses its own `String` and the [shared storage runtime’s](../../src/runtime/storage.rs) `Buffer(Rc<Vec<u8>>)`. Neither Rust object layout is a wire contract.

The [direct emitter](../../src/backend/direct.rs) makes its own Wasm function indices, wrappers and exports. A [direct buffer](../../src/backend/direct/storage.rs) uses a descriptor with length and payload address in transactional storage. A [direct string](../../src/backend/direct/strings.rs) uses a stable descriptor whose payload can move. Its temporary storage assumes strings end at the export boundary. Both representations contain accessible bytes. Exposing either descriptor would give the caller the wrong layout and lifetime.

The [binding registry](rust-bindings.md) is closed over operations reviewed in Rust. Module `use:` resolves knotforth definitions. Neither declares an arbitrary host function. [Text](../../stdlib/text.kf) has a UTF-8 prefix operation and [Bytes](../../stdlib/bytes.kf) has slice and range copy. Neither offers checked decimal parsing or value-producing integer formatting.

### Reproduce the scalar control

Run in a scratch directory. Predict which module exports memory before inspecting it.

```sh
printf '%s\n' 'export : square ( i32 -- i32 ) dup * ;' > probe.kf
printf '%s\n' 'package kforth:probe;' 'world scalar { export square: func(n: s32) -> s32; }' > scalar.wit
for target in wasm wasm-direct; do
  core=$(kforth build probe.kf --target "$target") || exit 1
  node -e 'const m = new WebAssembly.Module(require("fs").readFileSync(process.argv[1])); console.log(WebAssembly.Module.imports(m), WebAssembly.Module.exports(m))' "$core" || exit 1
  wasm-tools component embed scalar.wit "$core" -o embedded.wasm &&
    wasm-tools component new embedded.wasm -o component.wasm &&
    wasm-tools validate component.wasm &&
    wasmtime run --invoke 'square(4)' component.wasm || exit 1
done
```

<details><summary>Observed results and a counterexample</summary>

On the pre-extension 0.12.0 CLI, both scalar components returned 16. Both core modules had zero imports. Rust-backed Wasm exported `memory` and `square`; direct Wasm exported only `square` for this program. With `export : count ( Buffer -- i32 ) drop 0 ;` or `export : call ( i32 -- Buffer ) buffer ;`, `kforth check probe.kf` refused the signature. Tools used were wasm-tools 1.264.0 and Wasmtime 52.0.0. These checks establish a scalar compatibility baseline. Current owned exports are tested separately below.

</details>

## Stage 1 decision and implementation

Stage 1 uses wasm32 and UTF-8 with both `wasm` and `wasm-direct`. Permit owned `Buffer` and `String` values at the boundary and retain the current single-result word model. Reuse the checker’s move and loan rules. Reject reference parameters/results, cells and raw addresses. Let the interpreter run the same word body with ordinary owners. A target lacking the adapter diagnoses the exported signature before publishing an artifact.

For the first adapter, copy between a bounded exchange allocation and a knotforth owner. The host adapter lowers the input into guest linear memory allocated via `cabi_realloc`. Check the allocation extent, lengths, arithmetic and UTF-8 before constructing the owner. Release the exchange input once adopted by copy. Charge existing memory/work limits, including the zero-length case. Returning a value consumes the word’s owner. The wrapper puts its bytes and a pointer/length result record in guest exchange storage that survives the call. For this exported indirect result the core function returns the record’s address. After the host lifts the value, the generated post-return function releases that storage exactly once. Validation and word errors drop temporary owners and the draft store before trapping. Commit state after checking retained storage and preparing any returned payload. While a result is outstanding, a second export or allocation traps. Keep the machinery conditional on a signature that needs it. [Canonical ABI](https://github.com/WebAssembly/component-model/blob/main/design/mvp/CanonicalABI.md)

Require two separate host cases. Reverse the UTF-8 bytes of `é` as WIT `list<u8>` and expect hex `a9 c3`. Echo `é` as WIT `string` and expect the original character. The reversed bytes cannot form the proposed String result. The core/host fixtures must also exercise empty values, repeated calls, traps, length limits and the legacy scalar surface.
The accepted fixtures use `(i32, i32) -> i32` for either owned identity shape and `(i32) -> ()` for post-return. The allocator supports byte alignment and the backend supports up to 16 flattened input parameters. Each exchanged value is limited to 1 MiB and staged input lengths total at most 4 MiB. Buffer copies charge buffer work, and text copies charge text work. Modules with owned exports use the existing instruction and text meters. Wasmtime 52.0.0 and wasm-tools 1.264.0 passed both one-function worlds. See the [replay and worked trace](../learning/wasm-exports.md).


## Delivery and target decisions

Stage 1 ships in this checkout. Stages 2–5 remain planned.

| Stage | User-visible acceptance | Target scope |
| --- | --- | --- |
| 1 · Exports | One-function WIT worlds call reverse-bytes and echo-text after an explicit wrap. A generic HTTP byte pump can call a knotforth body handler. | Both Wasm targets. Direct emission keeps live exchange allocations outside resettable scratch. [Downstream results](../evaluations/direct-owned-exports.md). |
| 2 · Imports | Node supplies a named integer add, then a byte/text host call that exercises indirect imported results. | Rust-backed Wasm and a deterministic interpreter test host. Direct can reject the new declarations until its index allocation and storage are adapted. |
| 3 · Packaging | A build from a local WIT world emits a validated component with versioned interface names. | A new opt-in component target wrapping the Rust-backed reactor. Invoke pinned compatible wasm-tools locally from the driver. Preserve existing browser and WASI Preview 1 targets. |
| 4 · HTTP | Fixed GET, then bounded binary POST echo through a real HTTP component host. | Component target and interpreter fixtures for pure logic and resource traces. Raw core modules alone cannot serve the interface. |
| 5 · Text | Checked decimal parse and owned decimal text, including negative values and overflow. | Ordinary library words wherever possible. Exercise interpreter, native, WASI and both Wasm backends. This stage can proceed independently of HTTP. |

With each shipping stage add a tested example to the canonical `docs/llm-guide.md` and verify it from a freshly initialized project. At the first delivery make the three referenced language, library and specification guides accessible offline from that project, with working local links or equivalent self-contained reference sections. Preserve customized guides. Keep unsupported features clearly marked in the installed guide. The final consumer gate runs the downstream scoring fixtures over HTTP using only knotforth application sources.

The first downstream handler now supplies concrete Stage 5 fixtures for quoted JSON, UTF-8 byte access, decimal output and parser state. Its test generator and outstanding coverage questions are recorded in the [bowling developer feedback](bowling-developer-feedback.md).

## Stage 4 boundary from the interface definitions

Use WASI 0.2.3 as the **planning pin**. Check the selected wasmCloud host against this pin before freezing fixtures. The incoming handler receives two owned resources and returns no value. The response is delivered by consuming the outparam with a result. This requires resource identity, typed borrows, ownership transfer, and generated drop imports. Test that a second response cannot use the consumed outparam. [Incoming handler](https://raw.githubusercontent.com/WebAssembly/wasi-http/v0.2.3/wit/handler.wit)

For fixed GET use method/path, fields, status, outgoing body, and output stream. Account for `method.other(string)`, optional path, `u16` status, header byte values and the full layout of reachable error variants. Header construction from a list takes tuples of name and value. Drop the output stream before finishing the body with optional trailers. For POST, consume the incoming body, take its stream once, release the stream before the body, and route each exit through typed cleanup. Keep generated layouts for all variants of the selected signatures even when the handler only distinguishes success from failure. [HTTP types and resource lifetimes](https://raw.githubusercontent.com/WebAssembly/wasi-http/v0.2.3/wit/types.wit)

Stream reads take a `u64` length. Generate a bounded widening adapter for that parameter. Distinguish a short read, an empty read, closed, and a failure carrying an owned I/O error. Chunk blocking writes to the WIT limit of 4,096 bytes. Use synchronous blocking stream operations for the first service. Outbound HTTP, arbitrary WIT worlds/types, asynchronous polling and inspecting trailers can wait. Dependency type definitions may still be needed to validate the world. [Stream operations](https://raw.githubusercontent.com/WebAssembly/wasi-io/v0.2.3/wit/streams.wit)
