# Lessons 33–36 · Calling Rust from knotforth v0.7.0

Start a fresh `kforth repl` or reset the browser session before each lesson. The rightmost cell is on top. In the browser the stack panel displays the top first. Try **Examples → Checksums** to see the same owner read twice.

## 33. What crosses the Rust boundary?

Predict the final stack before running these lines.

```forth
"123456789" string
& crc32
swap & len
```

<details>
<summary>Follow the owner and the two loans</summary>

| After | Stack, bottom to top |
|---|---|
| `string` | owned text |
| `&` | owned text, shared loan |
| `crc32` | owned text, −873187034 |
| `swap` | −873187034, owned text |
| `& len` | −873187034, owned text, 9 |

The [checker](../../src/checker/loans.rs) tracks a reference by identity even when a shuffle moves it. The [runtime](../../src/runtime/mod.rs) reads the owner through that reference. The read finishes before the second loan begins. A traditional Forth address and count alone would not express this restriction.

</details>

## 34. Why is a valid call rejected?

The first line commits an owner. Run each remaining line separately. Repair the failing calls while keeping the owner.

```forth
"é" string
crc32
&mut swap & crc32
& len
```

<details>
<summary>Find the first illegal operation</summary>

`crc32` expects a shared loan. In the third line `&` conflicts with the earlier exclusive borrow. Neither submission commits. The last line leaves `[ String("é"), 2 ]`. Type `drop & crc32` to get `[ String("é"), 235179326 ]`. Check `see crc32` for the contract.

A Rust crate can offer many algorithms. The [registry](../../src/bindings/mod.rs) exposes only reviewed words. Try `crc32c` to see a dictionary failure. A path such as `crc::Crc` fails earlier at the parser. Compare [the rejection tests](../../tests/bindings.rs).

</details>

## 35. When is the crate needed?

Enter this definition and call in a fresh session. Predict whether the compiler can omit the crate because the call is indirect.

```forth
: hash ( -- i32 ) "abc" string & crc32 nip ;
' hash execute
```

<details>
<summary>Trace the private body into a package</summary>

The token names `hash`. Execution starts with an empty stack, hashes three bytes and drops the owner with `nip`, leaving 891568578. The [dependency scan](../../src/backend/dependencies.rs) sees the emitted body even when the caller mentions only its token. The standalone program needs the locked crate. A template never instantiated can be omitted.

Run `kforth build examples/checksum.kf` and compare its generated Cargo.toml and Cargo.lock with those for `examples/math.kf` under `target/kforth`. The browser interpreter already includes the approved wrapper. Running a line on a phone needs no Cargo installation.

</details>

## 36. Could five hosts agree on a wrong answer?

Predict the signed results of `ascii`, `empty`, `accent` and `reuse` in [checksum.kf](../../examples/checksum.kf). How would you detect a single incorrect bit in the shared Rust wrapper?

<details>
<summary>Compute expectations independently</summary>

Run this with Python 3. The reference uses zlib and explicit bytes, independently of the knotforth parser and Rust crate.

```python
import zlib

for data in (b"123456789", b"", bytes.fromhex("c3 a9")):
    bits = zlib.crc32(data)
    cell = bits if bits < 2**31 else bits - 2**32
    print(data.hex(), hex(bits), cell)
```

| Probe | Input bytes in hex | Expected cell on each path |
|---|---|---:|
| `ascii` | 31 32 33 34 35 36 37 38 39 | −873187034 |
| `empty` | no bytes | 0 |
| `accent` | c3 a9 | 235179326 |
| `reuse` | same as `ascii`, second read | 9 |

The first result is 0xCBF43926. Subtract 4,294,967,296 from 3,421,780,262 to interpret the same bits as signed. The last result comes from `len` after consuming the checksum. It independently checks ownership.

Follow [host setup](../development.md) with `crc` 3.4.0 and `crc-catalog` 2.5.0. Then run these commands from the checkout.

```sh
cargo fetch --locked
cargo test --frozen --test bindings
python3 tests/hosts.py
python3 tests/browser.py
```

The [compiled suite](../../tests/hosts.py) runs fresh native, WASI and browser builds. For one native comparison it flips the lowest expected bit. The error must name `examples/checksum.kf` and show expected −873187033 versus actual −873187034. An unavailable compiler cannot satisfy this check. The normal run then requires the original answer. The suite also withholds the Cargo cache and checks that an old executable cannot masquerade as a new build.

The [interactive suite](../../tests/browser.py) compares terminal and browser results with the same reference and checks rollback after a conflicting loan. It exercises the standalone page with the network disabled.

</details>

Try the eight v0.7.0 [practice prompts](practice.jsonl) before opening the [answer key](checks.md#phase-9--v070).
