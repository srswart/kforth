# Standard library

## Selecting a module

[`space` and `spaces`](../../src/checker/standard.kf) are checked before user definitions in every project. Other standard modules are ordinary knotforth source. To use [Numeric](../../stdlib/numeric.kf), supply its source once per project and put `use: Numeric` at the start of each scope that calls it. Even `Numeric::clamp` requires the import.

| Host | Supply the module |
| --- | --- |
| CLI | `kforth check examples/clamp.kf --stdlib numeric` or `kforth build examples/clamp.kf --target wasm-direct --stdlib numeric`. In the binary kit use `clamp.kf` in the top directory. |
| Terminal | Start `kforth repl --stdlib numeric` and enter `use: Numeric`. `clear` keeps the module and import. After `reset`, restart with the option to supply it again. |
| Offline playground | **Examples → Numeric helpers** opens the [caller](../../examples/clamp.kf) and its library. For an existing project use **Libraries → Add Numeric** and insert the import in the caller. **Run** loads the console. **Compile** builds a separate module for exported calls. |
| Embedded host | Pass the text returned by [`libraries::standard_module("numeric")`](../../src/libraries.rs) in the usual library list. JavaScript callers can supply the file text with their other [project libraries](repl-contract.md#project-libraries). |

The executable and the offline HTML each embed the same source at build time. The kit also includes editable copies. Use `--lib stdlib/numeric.kf` from the checkout or `--lib numeric.kf` from the kit to try edits. Other `--lib` files can accompany `--stdlib`. The playground appends Numeric to existing files and disables each standard module button when its filename is already attached. **Replace files** replaces the entire list. The standard module counts towards interactive source limits.

**Versioning.** Bundled modules follow the knotforth release. There is no independent version selection or package lookup. Pin the compiler revision for reproducible development builds. To keep a particular source revision across upgrades, save the file with your project, select it explicitly and recheck with the new compiler. Changing an existing helper's effect or meaning is a compatibility change even if its name stays the same.

**Names.** Selection and imports ignore ASCII case. The [ordinary module rules](prototype-contract.md#phase-12-modules-and-libraries) apply. Projects can still define their own `Numeric`. Supplying both copies fails with a duplicate module error, regardless of file name. A local `clamp` takes precedence from its declaration onward. Use `Numeric::clamp` to call the public library word there. The helper `ordered-clamp` is private. Only explicit root exports appear in the Wasm API.

## Numeric

Both words have effect `( i32 i32 i32 -- i32 )`. Push the value first and the two bounds next, in either order. `clamp` returns the nearest point in the closed signed interval. `in-range?` returns −1 if the original value belongs to that interval and 0 otherwise. Equal bounds describe one point.

| Input, top at right | `clamp` | `in-range?` |
| --- | ---: | ---: |
| `-2 0 10` | 0 | 0 |
| `0 0 10` | 0 | −1 |
| `5 0 10` | 5 | −1 |
| `10 0 10` | 10 | −1 |
| `11 0 10` | 10 | 0 |
| `5 10 0` | 5 | −1 |
| `8 3 3` | 3 | 0 |
| `3 3 3` | 3 | −1 |
| `0 -2147483648 2147483647` | 0 | −1 |

See [Lesson 88](../learning/phase-18.md) for the stack trace and [library tests](../../tests/libraries.rs) for the boundary checks.

## Text and Bytes

Supply either module separately or both together. Build [the example](../../examples/ranges.kf) with `kforth build examples/ranges.kf --target wasm-direct --stdlib text --stdlib bytes`. For the terminal, use `kforth repl --stdlib text --stdlib bytes`. In the playground choose **Examples → Text and bytes**, or use **Libraries → Add Text** and **Add Bytes**. Each import belongs at the beginning of the calling scope.

```forth
use: Text use: Bytes
"é!" string 2 prefix PrefixResult.*
clear
3 buffer &mut 1 169 b! 1 1 slice CopyResult.* & 0 b@
```

The first result contains `"é!"` and `"é"`. After `clear` the last line leaves the three-byte source, a one-byte destination and 169. The byte `0xA9` alone would be invalid UTF-8.

| Public word | Stack effect | Result |
| --- | --- | --- |
| [`Text::prefix`](../../stdlib/text.kf) | `String i32 -- PrefixResult` | The original `source` and an independent `part` containing the first *count* UTF-8 bytes. |
| [`Bytes::copy-range`](../../stdlib/bytes.kf) | `Buffer Buffer i32 i32 i32 -- CopyResult` | Push source, destination, source offset, destination offset and count. Returns `source` and `destination` with just the specified destination bytes replaced. |
| `Bytes::slice` | `Buffer i32 i32 -- CopyResult` | Push source, offset and count. Allocates an exact-size destination and calls `copy-range` at destination offset zero. |

Use `& len` on a string or buffer to inspect its byte count and keep the owner. Use `PrefixResult.*` or `CopyResult.*` to unpack the pair in declaration order. Selecting `PrefixResult.part` or `CopyResult.destination` consumes the record and drops its source. Keep the pair if both owners are needed. The checker rejects passing a borrowed owner into these words.

Both offsets and counts are nonnegative. A zero-length range is valid through the end of the source and destination, including in empty buffers. A prefix can be empty or the entire string. Any interior endpoint must start a new Unicode scalar. There is no rounding, truncation or text decoding of buffers. See [storage and costs](storage.md#checked-ranges) and [Lesson 89](../learning/phase-18.md#89--when-is-one-byte-too-few).

**Compatibility.** The new checked primitives `utf8-prefix` and `bcopy` are globally reserved. Rename any existing definitions with those spellings. The public helper names and records stay in their modules.

## Sequences

Use `kforth repl --stdlib sequences` or **Libraries → Add Sequences**. The [bundled source](../../stdlib/sequences.kf) declares `Ints` for integers and `Strings` for owned strings. Its `int-pair ( i32 i32 -- Ints )` pushes the left argument first into a sequence of capacity two.

```forth
use: Sequences
3 7 int-pair &mut Ints.pop swap & len nip
```

The terminal prints `[ 7, 1 ]`. To compile [the example](../../examples/sequence-demo.kf), use `kforth build examples/sequence-demo.kf --stdlib sequences --target wasm-direct`. In **Examples → Typed sequences**, compile and call `last`, `remaining` and `label-size` for 7, 1 and 6.

### Declaring a collection

Declare a new type directly in a caller or library. Only the bundled names require the Sequences module.

```forth
record: Label ( id i32 text String ) ;
sequence: Labels Label ;
1 Labels &mut 42 "é🙂" string Label Labels.push
&mut Labels.pop nip Label.text & len nip
```

Here `Labels` owns a single `Label` until `pop` transfers it back. `nip` drops the empty collection. The remaining operations move out the text and count its six UTF-8 bytes. The checker rejects `& 0 Labels.at` because it would copy the owner.

For `sequence: S E ;` use `i32`, `String` or an earlier record for `E`. Each declaration has its own identity, including its module path. Type names follow record spelling rules and reserve the prefix `S.`. The effects below show just the arguments consumed. Both `&` and `&mut` leave the owner below the temporary loan.

| Word | Stack effect | Behavior |
| --- | --- | --- |
| `S` | `i32 -- S` | Make an empty sequence with capacity 0 through 1,024 inclusive. |
| `len` | `&S -- i32` | Count live elements. |
| `S.capacity` | `&S -- i32` | Read the original slot limit. |
| `S.push` | `&mut S E --` | Move the value to the end. Fail if full. |
| `S.pop` | `&mut S -- E` | Remove the last element and move it to the stack. Fail if empty. |
| `S.at` | `&S i32 -- E` | Copy an integer or wholly copyable record. The index must satisfy `0 ≤ index < len`. |

Each operation ends its input loan. A loan saved on the return stack still blocks conflicting access. Even `Ints` has one owner. Neither `dup` nor `clone` is available on a sequence. Move it through a private word or a generic such as `generic: keep ( T -- T ) ;`. Sequences cannot be record fields, elements of another sequence, task arguments or results, channel messages or host parameters or results. Worker bodies cannot use sequence operations. Pop a transferable element before sending it.

For failure recovery and nested payload costs see [bounded sequences](storage.md#bounded-sequences). [Lesson 90](../learning/phase-18.md#90--who-owns-the-last-label) traces the owner through a failed read.

## Ordered maps

Start `kforth repl --stdlib maps` or choose **Libraries → Add Maps**. The [bundled module](../../stdlib/maps.kf) defines `IntMap` for integers, `StringMap` for strings and `one-entry ( String i32 -- IntMap )` for a populated map of capacity one. A local `map:` declaration needs no library.

```forth
use: Maps
"red" string 0 one-entry
& "red" string IntMap.has? swap & "blue" string IntMap.has? nip
```

The terminal prints `[ -1, 0 ]`. The first key is present with value zero. The second is absent. A lookup consumes the supplied string. To keep a query, explicitly `clone` the string and arrange the copy above the loan.

### Choosing the value type

```forth
record: Label ( id i32 text String ) ;
map: Labels Label ;
1 Labels &mut "home" string 4 "é🙂" string Label Labels.put
&mut "home" string Labels.remove nip Label.text & len nip
```

The result is 6. Removal transfers the whole label to the stack. A shared read of that label would create a second owner of its text and fails checking.

For `map: M V ;`, choose `i32`, `String`, an earlier record or enum, or an option of one of these types for `V`. The same [type naming and ownership rules as sequences](#declaring-a-collection) apply. Each operation consumes its temporary loan. The map owner remains beneath it.

| Word | Stack effect | Behavior |
| --- | --- | --- |
| `M` | `i32 -- M` | Reserve a fixed capacity from 0 through 1,024. Start empty. |
| `len` | `&M -- i32` | Number of keys present. |
| `M.capacity` | `&M -- i32` | Original entry limit. |
| `M.put` | `&mut M String V --` | Append a new entry or replace and drop the old value in place. Replacement succeeds at capacity. A new key in a full map fails. |
| `M.has?` | `&M String -- i32` | Return −1 if present and 0 if absent. |
| `M.find` | `&M String -- ?V` | Copy a present value into `Some` or return `None`. Requires a copyable value with room for the tag within the 64-value layout limit. |
| `M.get` | `&M String -- V` | Copy a copyable value. A missing key fails. |
| `M.remove` | `&mut M String -- V` | Move out the value and discard the stored key. A missing key fails. |
| `M.key-at` | `&M i32 -- String` | Return an independent key copy at an index from zero through `len - 1`. Out-of-range indices fail. |

Keys compare by exact UTF-8 bytes, including case. Empty keys are valid. `"é"` and `"é"` (U+0065 followed by U+0301) are different keys. Keys may contain up to 1,024 bytes. These rules apply even though knotforth word lookup ignores ASCII case.

Read `key-at` in ascending index order to visit entries in insertion order. Replacing A in [A, B] leaves [A, B]. Removing and reinserting A gives [B, A]. Removing during iteration changes subsequent indices. For a copyable value, `& 0 M.key-at >r & r> M.get` reads the first value of a nonempty map. A conflicting loan saved on either stack blocks mutation.

Compile [the example](../../examples/map-demo.kf) using `kforth build examples/map-demo.kf --stdlib maps --target wasm-direct` or **Examples → Ordered maps**. **Run** gives 7. **Compile** opens an export selector. Expect `score` and `first-score` to give 7, `count` to give 2, `has-zero` to give −1 and `missing` to give 0. See [storage costs](storage.md#ordered-map-storage) and [Lesson 91](../learning/phase-18.md#91--is-zero-a-missing-key).

## Collection algorithms

Start `kforth repl --stdlib sequences --stdlib maps`. These are ordinary definitions in [Sequences](../../stdlib/sequences.kf) and [Maps](../../stdlib/maps.kf).

```forth
use: Sequences
use: Maps
[ { . } ] make each-int show
[ { swap 10 * + } ] make fold-ints encode
3 7 int-pair show 1 encode
.s
```

`show` prints `3 7` and returns the same owner. `encode` consumes it and leaves 137. Each `make` creates a word with a checked body. The quotation is supplied once at definition time.

| Word or template | Effect of a call | Work and ownership |
| --- | --- | --- |
| `each-int` | `( Ints -- Ints )` | Visit from index zero. The callback takes one copied `i32` and leaves nothing. |
| `fold-ints` | `( Ints i32 -- i32 )` | Start with the given seed. Each step takes the accumulator below the next integer and returns one `i32`. Drop the sequence at the end. An empty input returns the seed. |
| `sum` | `( Ints -- i32 )` | Fold with wrapping addition from zero. |
| `reverse-strings` | `( Strings -- Strings )` | Reserve space for the live length. Pop each owner into the new sequence, reversing order without copying the string contents. |
| `tally` | `( IntMap String -- IntMap )` | Consume a token. Insert 1 or increment the stored count with wrapping `1+`. Updating a key preserves its position, even at capacity. |

The [quotation checker](../../src/checker/quotation.rs) starts with only the declared inputs and an empty return stack. A typed token such as `' step` inside the quotation supplies the signature for `execute`. The loan used by `Ints.at` ends before the callback runs. A callback can print or change a cell, but cannot take the loop's owner or index. The [failure fixture](../../tests/fixtures/algorithm-work.kf) tests recovery when a later iteration divides by zero.

### Try both examples

From a checkout, build either program with the following commands. For the kit, omit `examples/`. Select `native`, `wasi` or `wasm` in place of `wasm-direct` to change targets.

```sh
kforth build examples/sequence-sum.kf --stdlib sequences --target wasm-direct
kforth build examples/word-frequency.kf --stdlib sequences --stdlib maps --target wasm-direct
```

| Playground example | Run or `main` | Compile and call |
| --- | ---: | --- |
| [Sequence sum](../../examples/sequence-sum.kf) | 8 | `total` → 8, `empty` → 0, `order` → 368 |
| [Word frequency](../../examples/word-frequency.kf) | 2 | `coffee` → 2, `tea` → 1, `first-count` → 2 |

`frequencies` in the example takes a sequence of **already separated tokens**. It compares exact UTF-8 bytes. It reverses the sequence before popping so that the first occurrence of each token determines the key order. `tally` saves the key for `put` and uses one query copy for `find`. A present count (including zero) is incremented, and a missing key starts at one. No step clones the whole collection.

### How much work fits?

For `n` integers, each traversal spends `n` [sequence units](storage.md#bounded-sequences) on indexed reads, plus any work in the callback. Reversal spends `1 + 3n` on reservation, pops and pushes. The [map search](storage.md#ordered-map-storage) is linear per query, so building a table can take quadratic work.

Consider `n` distinct tokens of 1–64 bytes each. Build the input with capacity `n`, call `frequencies` and read `len` in one submission. Each new key passes over `i` previous entries twice, once for lookup and once for insertion. Each comparison costs two units.

| Operation | Sequence units |
| --- | ---: |
| Reserve and fill input | `1 + 2n` |
| Reverse, then pop into the counting loop | `1 + 4n` |
| Reserve the map and write entries | `1 + 4n` |
| Search before each insertion | `4 × (0 + … + n−1)` |
| Total | `2n² + 8n + 3` |

The [boundary test](../../tests/algorithms.rs) spends 65,517 units at 179 tokens. At 180 it needs 66,243, beyond the 65,536-unit limit. Repeating one short key 1,024 times fits because each search visits at most one entry. Longer queries, prebuilt inputs and extra lookups change the calculation. Text and execution limits apply independently. See [Lesson 92](../learning/phase-18.md#92--what-can-the-callback-see).

## Name inventory

Before adding a public word, check `words` in a fresh terminal, [the checker](../../src/checker/mod.rs) and [bindings](../../src/bindings/mod.rs). The following 90 builtins and seven binding names are reserved in this revision. `invert` also selects integer bit inversion for an i32.

| Group | Spellings |
| --- | --- |
| User interface | `ui-button ui-label ui-canvas marker! text! on-click on-point` |
| Tasks | `channel send recv close spawn join` |
| Execution and staging | `execute param splice` |
| Storage | `take-buffer buffer b@ b! bcopy bspan @ !` |
| Output | `emit cr .` |
| Return stack | `>r r> r@` |
| Data stack | `dup swap drop over rot -rot nip tuck 2dup 2drop 2swap 2over depth` |
| Arithmetic | `+ * - 1+ 1- 2+ 2- negate abs 2* 2/ min max / mod /mod */ */mod` |
| Comparisons and flags | `= 0= <> 0<> < 0< > 0> <= 0<= >= 0>= true false u< u> within` |
| Bitwise | `and or xor lshift rshift` |
| Ownership and strings | `string clone append & &mut push utf8-prefix len` |
| Bindings | `sample grayscale invert width height red crc32` |

- [Local names](../../src/syntax/mod.rs) consist of printable non-space ASCII excluding `: ; ( ) " \`. Signed and unsigned decimal literals and `--` are unavailable. This excludes spellings such as `module: use: generic: record: sequence: map: compiler: captures( code( define:`.
- Control words `if else then begin while repeat until` and checker names `export image str i32 variable constant buffer: make ' [ ] { }` are reserved. The two default words already occupy `space spaces`. The program entry `main` must be private with effect `( -- i32 )`. Record, sequence and map types also exclude `buffer string i32 image str`.
- The console interprets commands such as `.s help words clear reset see exit quit` in command position. Keep new names distinct from these commands.
- For portable exports avoid the `__` prefix and the [linker names](../../src/backend/mod.rs) `memory _start _initialize memcpy memset memmove memcmp abort malloc free realloc calloc rust_eh_personality`.


## Protocol text and exact bytes

| Word | Effect | Result |
| --- | --- | --- |
| `utf8@` | `&String i32 -- i32` | Read one unsigned octet and end the loan. A negative offset or an offset at or beyond the length traps. |
| `utf8-bytes` | `&String -- Buffer` | End the loan and copy all UTF-8 bytes to a new owner. The normal 1 MiB allocation limit and 4 MiB buffer work budget apply. |
| `Bytes::from-text` | `String -- Buffer` | Convert and discard the input owner. |
| `Bytes::first-difference` | `Buffer Buffer -- i32` | Consume both owners. Return the first differing byte offset, the shorter length for a prefix, or −1 for equality. |
| `Bytes::read-next` | `Cursor -- ReadResult` | From a nonnegative byte offset, return the updated cursor and unsigned byte. At EOF the offset stays put and the byte is −1. |
| `Text::decimal` | `i32 -- String` | Format signed ASCII decimal, including zero and both i32 endpoints, without printing. |
| `Text::parse-decimal-result` | `Buffer -- DecimalResult` | Return `Ok(i32)` or `Err(DecimalError)`. Invalid syntax takes precedence over overflow anywhere in the input. [Grammar, stack traces and target support](../learning/tagged-enums.md) |
| `Text::parse-decimal` | `Buffer -- ParsedDecimal` | Parse the whole input. Accept one optional ASCII sign and one or more digits. Unpack to value and −1 on success, or zero and zero on failure. |

Select these opt-in modules with `--stdlib bytes --stdlib text` for standalone files. In locked projects supply the ordinary module sources inline or through a locked source package. Import each module in the calling scope. The two primitive names are globally reserved.
