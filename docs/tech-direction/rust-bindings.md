# Reviewed Rust bindings

A binding is an entry in a closed Rust table. Use the same [registry](../../src/bindings/mod.rs) for source lookup, reserved names and dictionary help. There is no registration word or FFI in kforth. The operation identity determines its contract. Rust requires exhaustive matches in the interpreter and code generator. The [registry tests](../../src/bindings/tests.rs) also reject malformed descriptors, ambiguous names and absent wrappers.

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
