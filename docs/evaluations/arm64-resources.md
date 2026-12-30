# Apple Silicon owned-resource and scorer qualification

On macOS 27.3 with SDK 27.3, the ARM64 executable, Rust-backed Wasm module and direct Wasm module returned the expected status and exact reply bytes for all 11 requests below. Each target processed the corpus in order on one store. The C test host called the checked `handle ( Buffer -- Buffer )`, copied its result, then called the checked `status ( -- i32 )`. Each Wasm host used the module's allocator, copied the reply, completed post-return, and read status.

| Input in invocation order | Status | Exact UTF-8 reply |
| --- | ---: | --- |
| Full game | 200 | `{"score":167,"complete":true}` |
| `{"rolls":[7,4]}` | 422 | `{"error":"too_many_pins","roll":1}` |
| Two zero rolls after the rejection | 200 | `{"score":0,"complete":false}` |
| Single opening brace | 400 | `{"error":"bad_request"}` |
| Two zero rolls plus 1,703 spaces (1,718 bytes) | 200 | `{"score":0,"complete":false}` |
| Two zero rolls plus 1,704 spaces (1,719 bytes) | 200 | `{"score":0,"complete":false}` |
| Two zero rolls with space, tab, CR and LF | 200 | `{"score":0,"complete":false}` |
| Two zero rolls followed by form feed | 400 | `{"error":"bad_request"}` |
| Single byte FF | 400 | `{"error":"bad_request"}` |
| Two zero rolls padded to exactly 1,048,576 bytes | 200 | `{"score":0,"complete":false}` |
| Two zero rolls after the full-size body | 200 | `{"score":0,"complete":false}` |

The verifier checks each reply against independent literal expectations. Flipping the first reply byte with its status intact failed the comparison. The test host also rejected 1,048,577 input bytes before dispatch and produced no frame. That refusal is a host input limit. HTTP transport and its status handling belong to the downstream service.

## Toolchain and inputs

- knotforth implementation tested at `1efe240ebcd942391973fc33950056f1d53dfce0`. The development compiler embeds the matching ARM64 static archive at build time. Application links use Apple clang, `-arch arm64`, a macOS 13.0 deployment target and system libraries.
- Downstream checkout at `7d0f1fd7e639cf712c99bf140359bcbcda782355`. The locked project's `src/scorer/main.kf` had SHA-256 `e45185341fbb107d408d515c489f8270d8f2a70aafbe4e58e0767dd51baf4daf`. The adapter checks both export signatures before linking.
- Body-test seed 42 on `native` and `arm64-macos-direct` produced identical summaries with 129 passes, zero failures, and 256 applicable draws per law across three laws. The checked scorer entry points used erased contracts, just as the two `--contracts=off` Wasm builds did.
- The 11 concatenated little-endian status/length/payload frames had SHA-256 `fd18dbda88f546f6b6a4a858ae01344933e0f9cf9daf51f03312d803a8ea9bc5` on each target.

## Reproduce

Run from the knotforth checkout on an Apple Silicon Mac with the Apple Command Line Tools. The exact-reply comparison also uses Node and Rust's `wasm32-unknown-unknown` target. Pass the path of the bowling checkout as the last argument.

```sh
cargo build --locked
cargo test --locked -p kforth-arm64-runtime
python3 tests/arm64_macos/resources.py -v
python3 tests/arm64_macos/scorer.py ../083-wasm-test
```

The [resource suite](../../tests/arm64_macos/resources.py) also exercises independent clones, shared and exclusive loans, UTF-8 prefix boundaries, a moved compiler with Cargo and Rust absent from its PATH, two law seeds, and a successful tuple after a trapped tuple in the same process. Run `python3 tests/components/owned.py target/debug/kforth --bowling-project ../083-wasm-test` for the separate Wasm component and WIT checks. Both component targets passed their byte reversal, UTF-8 echo and scorer checks in this run.
