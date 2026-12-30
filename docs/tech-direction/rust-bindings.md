# Reviewed Rust bindings

A binding is an entry in a closed Rust table. Use the same [registry](../../src/bindings/mod.rs) for source lookup, reserved names and dictionary help. There is no registration word or FFI in knotforth. The operation identity determines its contract. Rust requires exhaustive matches in the interpreter and code generator. The [registry tests](../../src/bindings/tests.rs) also reject malformed descriptors, ambiguous names and absent wrappers.

## Reading an effect

| Word | Input | Output | Interactive work beyond the instruction | Failure |
|---|---|---|---|---|
| `sample` | empty | `Image` | bytes of a new sample | budget |
| `grayscale` | `Image` | `Image` | RGBA bytes and any snapshot copy | budget |
| `invert` | `&mut Image` | empty | RGBA bytes and any snapshot copy | budget |
| `width`, `height` | `&Image` | `i32` | fixed | none |
| `red` | `&Image i32 i32` | `i32` | fixed | pixel coordinates out of bounds |

`sample & width` leaves an image and 256. The shared loan ends when the call consumes it. `sample & swap grayscale` tries to move a borrowed owner. Consume the loan first, for example with `width drop` before moving the image. An integer on top selects bitwise `invert`. An image operation requires an exclusive loan for inversion.

## Admission checklist

1. Choose a stable operation identity, effect, work charge and error mapping. Owners move. Shared and exclusive inputs consume their respective loans. Return a fresh value or nothing. Reject escaping references.
2. Review licenses, target requirements, transitive dependencies, build scripts, features and unsafe code. Include only compiler-selected dependencies.
3. Implement the runtime and generated calls. Shared wrappers should keep byte representation and error behavior aligned. Charge work before performing it. An interactive error abandons the candidate submission. Compiled failures follow the [host contract](prototype-contract.md#build-and-host-contract).
4. Exercise case folding, ownership conflicts, help and indirect calls. Generated words use the same checker. Compile-time evaluation has a separate allowlist. Check an independent reference on every host before approving the word.

## Direct Wasm helpers

[ADV-BINDINGS-004](../../arrive/systems/081-freecast-core/advances/ADV-BINDINGS-004.md) covers all seven registry entries in v0.12.0. Rust and Cargo build the knotforth compiler itself. Once installed, `kforth build file.kf --target wasm-direct` generates Wasm MVP instructions in process with `wasm-encoder` 0.240.0 and validates the module with `wasmparser` 0.240.0. It needs no registry access, helper downloads, generated Cargo workspace or host imports.

The [dependency scan](../../src/backend/dependencies.rs) visits emitted bodies in order, including private, generated and specialized words. The [direct emitter](../../src/backend/direct/bindings.rs) declares one private function per distinct checked operation. It emits an image copy helper only for an image `clone`. A string mentioning `crc32`, an unused template and integer `invert` add no binding code. The registry supplies the signature. A missing implementation must fail the build. A new operation requires an explicit Rust match arm. The checker rejects unregistered words such as `crc32c`.

### Source and licensing

| Source | What the direct compiler uses |
| --- | --- |
| [CRC wrapper](../../src/bindings/crc32.rs) and [workspace lock](../../Cargo.lock) | The compiler reads the named ISO-HDLC constants from `crc` 3.4.0 and `crc-catalog` 2.5.0. The project’s instruction emitter processes the bytes with a reflected right shift and the reversed polynomial. No precompiled crate binary is linked into the generated module. The compiler itself includes these crates. Distribute their [MIT notices](../../src/bindings/NOTICE) with it. |
| [kforth-image 0.1.0](../../crates/kforth-image/src/lib.rs) | This repository supplies the quadrant palette, sample size and grayscale weights shared by both routes. The emitter writes the loops directly. Both are project source. The image crate is unpublished and declares no separate license. No external image library or asset is bundled. |

The shared constants and dependency selection are recorded in `e762859` and the portable code in `731b48d`. Review changes to the registry, crate pins, local image source and emitter together. Run `cargo test --locked --test bindings --test direct` and `python3 tests/hosts.py`. The CLI test removes Cargo from the path and uses an empty, offline Cargo home. The host suite checks the actual exports, absence of imports, independent checksums from Python zlib and all four channels of the filtered sample. Suspend the affected direct operation if the reference tests diverge.

### Ownership and work

A checksum consumes a shared loan, loads the string length and payload address, charges the live byte count and preserves the result bits in a signed cell. A capacity larger than the current length contributes no extra bytes. Direct calls share the 4 MiB text budget across literals, string operations and reads.

Compiled images begin as a 256 × 256 sample. The checked API cannot resize them or accept a host image. Each owner points to 262,144 row-major RGBA8 bytes in the call arena. `clone` reserves and copies fresh bytes. `grayscale` consumes and returns an owner. Exclusive `invert` changes only RGB. `red` checks x and y separately as unsigned integers before computing `4 × (256 × y + x)`. This catches negative indices as well as both upper edges.

A sample, a clone or a full transform spends one frame of the 16 MiB allowance. Dimension and pixel reads cost no image bytes. Dropping an owner gives no refund. An export reuses the arena from the beginning on each call, including after a trap. Memory may stay at its high-water mark. The [work fixture](../../tests/fixtures/binding-work.kf) checks that traps leave output unpublished and saved cells unchanged. Ordinary Rust-backed exports have no equivalent work meters. Interactive image loading and snapshot retention remain [REPL features](image-resources.md).

## Frozen packages

Install the Rust targets with `rustup target add wasm32-unknown-unknown wasm32-wasip1`. From this checkout, run `cargo fetch --locked` with registry access. Keep the same Cargo home when switching offline. Build the CLI with `cargo build --frozen` and the separate browser interpreter with `python3 web/build.py`. The interpreter includes all approved operations because its future source is unknown.

Each Rust-backed `kforth build` creates an independent Cargo workspace. Its [dependency scan](../../src/backend/dependencies.rs) sees all emitted definitions, including generated words and private execution-token targets. Skip uninstantiated templates. A source comment, a Rust-looking string and a user word's spelling confer no Cargo permissions. Arithmetic needs only `program`. Image operations embed the reviewed local `kforth-image` source. Neither requires an external crate.

Under a single build lock the [driver](../../src/driver/build/mod.rs) refreshes `program.rs`, `Cargo.toml` and `Cargo.lock` and runs Cargo with `--frozen` (locked and offline). Cargo must succeed and report the requested artifact for this invocation before the CLI prints a path. Old build files may survive failure. Treat stdout from the successful invocation as authoritative. A stale or unavailable dependency requires matching the compiler to its checkout and repeating preparation. A missing standard library requires the indicated Rust target.

Run `cargo test --frozen --bin kforth frozen_rebuild`. Its local path fixture permits a version change in the manifest. The old lock must fail, the reviewed lock must pass, then the absent fixture must fail even with the executable still present.

## CRC-32 review for v0.7.0

| Candidate | Review of published source and Cargo metadata |
|---|---|
| [crc 3.4.0](https://docs.rs/crc/3.4.0/crc/) | Selected. MIT OR Apache-2.0, Rust 1.83 minimum. Named CRC-32/ISO-HDLC parameters and a plain byte slice suffice. No default features enabled. The one normal dependency is [crc-catalog 2.5.0](https://docs.rs/crc-catalog/2.5.0/crc_catalog/), also MIT OR Apache-2.0. It declares no optional features or further dependencies. Both libraries use `no_std`, forbid unsafe code and disable build scripts. |
| [crc32fast 1.5.6](https://docs.rs/crc32fast/1.5.6/crc32fast/) | MIT OR Apache-2.0, Rust 1.63 minimum, `cfg-if` dependency, default `std` feature, a build script and architecture-specific unsafe SIMD kernels. It supports a portable implementation. The additional review surface buys little for this small teaching example. |

Cargo reported both as current releases at review. Both have public source histories and published updates since the earlier 3.3.0 and 1.5.0 releases considered. This is a portability and source review, with no independent security audit. The playground includes both [MIT notices](../../src/bindings/NOTICE) in its HTML. Include that file with distributed binaries that use these crates. Recheck maintenance, licensing and target behavior before upgrading.

The [workspace lock](../../Cargo.lock) and [program lock](../../src/backend/crc32.lock) pin both versions and registry checksums. Compare `cargo tree --frozen -p crc -e features` in each workspace and run `cargo test --frozen --test bindings` after a change. A registry entry alone cannot introduce a new package. Check the [manifest selection](../../src/backend/dependencies.rs) and the corresponding locks together.

### Word and representation

`crc32 ( &String -- i32 )` consumes one shared loan. The [wrapper](../../src/bindings/crc32.rs) reads the exact UTF-8 bytes without normalization, terminator or trailing newline. CRC-32/ISO-HDLC uses polynomial 0x04C11DB7, reflected input and output, initial state and final XOR 0xFFFFFFFF. The result preserves the 32 bits in a signed cell. Use CRC for accidental corruption checks only. It provides no authenticity.

The algorithm cannot fail and needs no host imports. Work is linear in the byte length. The REPL charges that many bytes on every call against its shared 4 MiB text budget, before hashing. Exhaustion rolls back the submission. The ordinary Rust-backed command and browser exports use the same wrapper without the interactive budget. Direct Wasm charges the bytes read. Staging stays restricted to its existing integer subset.

### Measured footprint

Release builds on Linux x86-64 with Rust 1.100.1. Compare `export : probe ( -- i32 ) "123456789" string & len nip ; : main ( -- i32 ) probe ;` with `crc32` in place of `len` in the same build directory.

| Artifact | Before binding, bytes | With binding, bytes |
|---|---:|---:|
| Interactive browser engine | 334,390 | 351,228 |
| Native command | 445,040 | 445,048 |
| WASI command | 68,915 | 68,919 |
| Browser export | 403 | 407 |

The tiny compiled probes use a fixed literal that an optimizer can fold. The interactive engine has to accept arbitrary future strings. Measure that engine separately when making size decisions.
