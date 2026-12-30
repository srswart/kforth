# Typed storage in knotforth

## Constants and variables

```forth
7 constant bonus
3 variable total
total @ bonus + total !
total @ bonus
```

In a fresh REPL the last line leaves `[ 10, 7 ]`. In a file put executable expressions inside definitions. See the [cell fixture](../../tests/fixtures/cells.kf).

Each declaration starts with a signed `i32` literal, followed by a keyword and a name. Declarations are top-level dictionary entries. They can precede or follow ordinary definitions and are visible to later entries. A declaration cannot evaluate an arbitrary expression or consume the previous prompt's stack. The name follows the same ASCII case, uniqueness, reserved-name and source-order rules as a word. It cannot be `main` or an export.

| Form | Data effect on use | Meaning |
| --- | --- | --- |
| `7 constant bonus` | `bonus ( -- i32 )` | Push the immutable value 7. |
| `3 variable total` | `total ( -- Cell<i32> )` | Push a typed location, initially holding 3. |
| `@` | `Cell<i32> -- i32` | Read the current integer. |
| `!` | `i32 Cell<i32> --` | Consume both operands and store the integer. |

Locations can be copied or saved on the return stack. Copies identify the same slot. Locations support no arithmetic, conversion to integers or host export. A user signature cannot name them. `42 0 !` and `42 bonus !` fail at `!`. A literal zero has no authority to write slot zero.

The checker records declaration metadata and resolves uses as calls. The interpreter and generated Rust give each running program its own state. An ordinary call shares the caller's store. A new command or new Wasm instance begins with the declared initial values. `see total` shows the original declaration. Use `total @` for the current value.

**Upgrade from v0.4.4**. Rename any user words called `constant`, `variable`, `@` or `!` and their calls, including mixed-case spellings.

## Owned buffers

`4 buffer &mut 3 42 b! & 3 b@ nip` leaves `[ 42 ]`. The owner stays under each loan. The final `nip` releases the owner. See the [buffer fixture](../../tests/fixtures/buffer.kf) for a private word that moves a buffer in and out.

| Word | Data effect | Rule |
| --- | --- | --- |
| `buffer` | `i32 -- Buffer` | Allocate 0 to 1,048,576 zeroed bytes. |
| `len` | `&Buffer -- i32` | Consume a read loan and report the length. |
| `b@` | `&Buffer i32 -- i32` | Read the byte at a zero-based index. |
| `b!` | `&mut Buffer i32 i32 --` | Write the final argument, 0 to 255, at the preceding index. |
| `clone` | `Buffer -- Buffer Buffer` | Make an independent copy. |
| `drop` | `Buffer --` | Release the owner. |

The checker tracks the owner through both stacks, branches, loops and private calls. As for strings and images, `dup` and `R@` cannot copy an owner. A loan saved by `>R` still prevents conflicting access. `b@` and `b!` each end their loan. An empty buffer has no valid index. The runtime checks signed lengths, offsets and values before conversion. There are no raw addresses or buffer exports.

Each submission or compiled call has 4 MiB of buffer work. Allocation, cloning and detaching snapshot bytes on the first write each cost the full buffer length. A range copy also costs the number of bytes transferred. Repeated writes to an already private allocation have no further byte cost. Dropping a temporary does not refund work. The cap counts payload bytes, independently of the instruction, image and text limits.

Rename older user words called `buffer`, `b@` or `b!` before upgrading.

## Checked ranges

The [standard modules](standard-library.md#text-and-bytes) use two checked primitives. The owners remain on the caller’s stack when the primitive consumes their loans.

| Primitive | Effect | Checked access |
| --- | --- | --- |
| `utf8-prefix` | `&String i32 -- String` | Read through one shared loan. Validate the byte count and return independent owned text. |
| `bspan` | `&Buffer &Buffer i32 -- i32` | Read the data using a 256-byte class table. The offset may equal the length. Charge one buffer-work byte per examined data byte, including a nonmember. At EOF charge zero. Both shared loans end, and owners may alias. |
| `bcopy` | `&Buffer &mut Buffer i32 i32 i32 --` | Borrow distinct buffers for reading and writing. Consume both loans with source offset, destination offset and count. |

**Text.** [The interpreter](../../src/runtime/mod.rs) and [generated Rust](../../src/backend/mod.rs) use checked `str::get`. [Direct Wasm](../../src/backend/direct/strings.rs) treats the count as unsigned for the length check, so a negative count also fails. Valid strings can be cut at the end or just before a byte whose top two bits are not `10`. No byte is read past the end. Combining marks and emoji sequences can span several Unicode scalars. The operation makes no guarantee about grapheme clusters. A successful prefix charges the copied length on hosts with a text meter, even when the result is dropped. The empty prefix still yields a distinct owner.

**Binary.** [The checker](../../src/checker/loans.rs) rejects aliased read and write access, including loans on the return stack. At runtime, [Rust storage](../../src/runtime/storage.rs) and [direct Wasm](../../src/backend/direct/storage.rs) first require `0 ≤ offset ≤ length`, then `0 ≤ count ≤ length − offset` for each buffer. This avoids an overflowing sum. Both ranges pass before charging or writing. Empty copies skip detachment. A nonempty copy charges the count and detaches the destination once if the previous session snapshot shares its bytes. The source needs no clone. `slice` first allocates a new zeroed buffer, so a successful slice costs twice the count. A negative or oversized slice length fails at allocation.

A failed submission restores the previous owners, bytes, output and stack. A compiled Wasm call traps before commit. A failed native or WASI command exits with an error. No in-place overlapping copy is provided. See [the range tests](../../tests/ranges.rs) and [stateful host fixture](../../tests/fixtures/range-work.kf).

## Named buffers and session lifetime

```forth
4 buffer: data
data take-buffer &mut 3 42 b! data !
data take-buffer & 3 b@ swap data !
```

The last line leaves `[ 42 ]`. The name pushes a copyable `Cell<Buffer>` location. Only `take-buffer ( Cell<Buffer> -- Buffer )` can move its owner out. A second take from the vacant cell fails at runtime. A zero-length owner still occupies its cell. `! ( Buffer Cell<Buffer> -- )` moves an owner into a cell, releasing any previous occupant. A replacement may have a different length. `@` cannot copy a buffer out. An outstanding loan blocks moving the owner back, even if the loan is on the return stack.

| Operation | Lifetime |
| --- | --- |
| Console input | Recheck the dictionary. Initialize only new entries. Publish the new stack, definitions, writes and output together on success. |
| Failure | Discard tentative changes and output. Keep prior cells, bytes, stack and definitions. |
| `clear` | Release stack owners. Preserve named state, including vacant slots. |
| `reset` or disposal | Release both stack and dictionary state. A new session starts empty. |
| Editor Run | Use a fresh session. A definitions-only program calls `main` once when present. Replace the existing session only on success. |
| Native or WASI command | Initialize once, run `main` and discard the state on exit. |
| Compiled browser Wasm | Initialize per instance. Commit successful exported calls and trap on failure. A fresh instance starts from the declared values. |

The declared initial buffer lengths must total at most 2 MiB. At commit, count **current** buffer bytes once across occupied slots and stack owners, up to 2 MiB. Locations, loans and rollback snapshots add no retained bytes. An over-limit temporary can be released before commit. Replacing a buffer releases the old capacity. Failures, including a failed retention check, discard tentative owners.

The per-submission work limit is separate. A declaration charges initialization once. An automatic `main` starts a fresh work allowance after initialization, as does each compiled call. Integer cells are bounded by the dictionary and excluded from the buffer payload budget. These are logical limits, not a bound on the process heap or the size of a Wasm linear memory, which can reuse pages after release.

Avoid naming new words `take-buffer`. See [lifetime checks](../../tests/storage.rs) and the [compiled rollback fixture](../../tests/fixtures/retained.kf).

## Direct Wasm transactions

[ADV-BACKEND-011](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-011.md) uses a single Wasm MVP memory per instance. The [emitter](../../src/backend/direct/storage.rs) represents a location or an owner by one private `i32`. The checker has already distinguished integers, cell locations, buffer owners and loans. Scalar exports pass integers directly. Owned exports copy bytes through a bounded exchange. A raw host writes its staged inputs and reads the published result or output range.

| Region in address order | Contents |
| --- | --- |
| Prefix | Address 0 represents vacancy. Reserve bytes 1–8,192 for optional output. An aligned descriptor at 8,196 represents an allocated empty buffer. |
| Working table from byte 8,204 | Each integer cell occupies four bytes. Each named buffer has a four-byte handle followed by a descriptor containing a length and payload address, both four bytes. The handle can point to another descriptor after a move. |
| Two snapshots | Each holds one table followed by room for 2 MiB of payload when there are named buffers. A private global selects the committed snapshot. Its handles are ready to use after copying the table into working memory. |
| Literal data | Each distinct text in an emitted body has one length and address pair followed by its UTF-8 bytes. |
| Optional owned exchange | A return record and staged byte ranges precede guest scratch. Pending allocations keep their addresses until consumed. An owned result reserves the first range until post-return. |
| Temporary allocations | Nonempty buffers use eight-byte descriptors followed by their bytes. String descriptors and payloads are separate. The cursor starts past literal data, live exchange inputs and any space reserved for an owned result. A call reuses pages left by earlier successes and traps. |

1. On entry, the [host wrapper](../../src/backend/direct.rs) resets the temporary cursor and work allowance, then copies the committed table if the export can write persistent state. The emitter follows word calls and treats indirect execution and task spawning as possible writes. A read-only wrapper addresses the committed table directly. Ordinary calls, including calls through execution tokens, share this attempt.
2. `take-buffer` clears the slot and moves the descriptor handle. `!` replaces a handle. A loan uses the same descriptor as its owner. A first write to committed bytes copies the payload into temporary storage and updates only the working descriptor. Later writes see the new address. Explicit `clone` copies independently. Newly allocated payloads are zeroed even on reused pages.
3. Before a possible writer returns, the compiler-generated code packs occupied buffers into the inactive snapshot. It checks the cumulative length before each copy and rebuilds handles for the destination slots. Only after every copy succeeds does it switch snapshots and publish output. A trap can leave bytes in scratch space or the inactive snapshot. The next call reads only the committed table.

The compiler calculates offsets in 64 bits and checks that even the largest arena and page rounding fit a positive Wasm `i32`. Each nonempty buffer allocation consumes at least one work byte, so buffer payload plus descriptors can occupy at most nine times the 4 MiB buffer allowance. Empty buffers share a descriptor. An unsigned check rejects negative or oversized lengths, indices and byte values before use. The allocator grows memory in 64 KiB pages as needed and traps if growth fails. Copy and zero-fill use MVP byte loops.

This prototype trades memory and copying for a simple commit rule. A named four-byte buffer still reserves two 2 MiB payload regions. Each successful possible writer repacks retained buffer payloads. Read-only wrappers skip both the entry table copy and the return-time repack. Scratch strings, sequences, maps and the output region are outside the retained buffer payload. Rust-backed Wasm clones its saved store on entry and publishes the draft on success. Reference-counted buffer payloads copy on mutation. Both paths preserve the previously committed storage after a trap. These implementation copies consume time but do not charge the language's work budget. See [lesson 75](../learning/phase-16.md#75--what-survives-a-failed-write).

## Direct Wasm strings

[ADV-BACKEND-012](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-012.md) adds call-local UTF-8 strings to the same arena. A [literal](../../src/backend/direct/strings.rs) is immutable. An owner has a separate 12-byte descriptor holding byte length, payload address and capacity. The address of the descriptor is the handle. Each field is a little-endian 32-bit integer. Even an empty string needs its own descriptor because it can grow.

- The checker validates moves and loan lifetimes. `&` and `&mut` copy the handle into a loan local. `len` reads the byte length. `push` uses the exclusive loan, and `append` takes and returns the owner. Growth reserves the larger of twice the capacity and the required length, copies the previous bytes and updates the same descriptor. `clone` acquires an independent descriptor and copies the source bytes.
- Dropping a loan ends access. Dropping an owner via `drop`, `nip` or `2drop` links its descriptor onto a free list. Reuse starts at length zero and may retain capacity. Old payloads stay in scratch space. At each export entry the wrapper resets the cursor, free list and text budget together. Strings cannot escape through a cell or the integer host interface.
- Every executed literal costs its UTF-8 length. `string` and `clone` each charge the source length again. `append` and `push` charge the suffix. `utf8-prefix` charges the copied prefix. Moving an owner, borrowing, reading and copying during growth cost no additional text work. Dropping gives no refund. The 4 MiB limit measures work, so it does not cap total allocated memory. The allocator checks each reservation with room for buffer work and page rounding. A failed reservation or charge traps before commit.
- The interpreter and task runtime use the same text allowance. Ordinary Rust-backed exports have no equivalent meter. The [boundary fixture](../../tests/fixtures/text-work.kf) exercises this difference and verifies that a failed direct call leaves the previous cell intact and output unpublished. See [lesson 76](../learning/phase-16.md#76--what-moves-when-a-string-grows).

## Bounded sequences

A [sequence](standard-library.md#sequences) has a logical capacity and a live prefix of length `len`. [Rust storage](../../src/runtime/storage.rs) keeps that capacity beside the vector. [Direct Wasm](../../src/backend/direct/sequences.rs) stores length and capacity in two 32-bit cells, then fixed-width slots. Each element's leaves occupy cells in declaration order. A record can have padding at the end of its slot.

The checker fixes an element weight `w` of one for an integer or a string handle. A record adds one to the sum of its field weights, recursively, up to 64. Buffer and image handles in records each weigh one. Payloads keep their own resource limits.

| Operation | Sequence work units |
| --- | ---: |
| Construct with capacity `c` in 0 through 1,024 | `1 + c × w` |
| Successful push, pop or indexed read | `w` |
| Read length or capacity | 0 |

A submission or compiled call has 65,536 units. Dropping an owner does not restore spent work. An empty sequence with `c = 1024` and `w = 64` already costs 65,537, so even a legal capacity can exceed the budget. The [REPL](../../src/repl/mod.rs) also limits retained reservations to 16,384 units across the stack. The retained text, buffer and image checks visit every live element, including nested fields. Popping into a separate stack position still counts that payload.

Push checks space before writing. Pop checks length, shortens the live prefix and transfers the last value. No word exposes a slot address. In direct Wasm the old bits may remain. Cleanup visits only live slots when releasing string handles. Touching the old last slot could release a string now held by the caller. The call arena resets on the next export.

A rejected submission preserves the previous stack and owners. A trapped Wasm call leaves saved state uncommitted and a subsequent call gets a fresh budget. The [sequence fixture](../../tests/fixtures/sequence-work.kf) tests recovery, including two strings embedded in one nested record.

## Ordered map storage

A [map](standard-library.md#ordered-maps) owns a private sequence of entries. [Rust storage](../../src/runtime/storage.rs) stores ordered pairs. The [direct Wasm emitter](../../src/backend/direct/sequences/maps.rs) writes a string handle in the first cell of every slot and flattens the value into the remaining cells. An entry weighs `w = 1 + value weight` under the [sequence rules](#bounded-sequences). Capacity, work and retention share the same limits as ordinary sequences. Retained text includes every live key and every string inside a value.

The linear search visits entries in order until it finds a byte-for-byte match or reaches the end. Each visited entry costs `1 + ceil(query bytes / 64)` units even if the lengths differ. A query over 1,024 bytes fails before search, including on an empty map. With 1,024 entries, a single search costs at most 17,408 units. Reading all keys by index is linear. Looking up every key again by name can take quadratic work.

| Operation | Work in addition to any search |
| --- | ---: |
| Reserve capacity `c` | `1 + c × w` |
| `len`, `capacity`, `has?` | 0 |
| Insert, replace or copy a value | `w` |
| Copy a key by index | `w` plus the normal string copy cost |
| Remove at index `i` from length `n` | `(n − i) × w` |

Only `put`, `get`, `has?` and `remove` search. A new entry takes ownership of the supplied key. On replacement the original key stays in place, the duplicate key and old value are discarded, and the new value moves in. Lookups discard the query. Removal charges the entire move before shortening the live prefix. It discards both key strings, moves out the result and shifts later entries left. A forward copy avoids overwriting a source before reading it. Cleanup skips the stale last slot.

The [work fixture](../../tests/fixtures/map-work.kf) reserves eight integer entries (17 units), inserts once (2) and misses with a 65-byte query (3). Each iteration costs 22. The shared 65,536-unit budget admits 2,978 iterations. Failed submissions roll back. Trapped Wasm calls skip commit and the next call starts with a new budget.

**Long queries.** The existing [host text budgets](#direct-wasm-strings) still apply independently. Consider a one-entry integer map built from a 1,024-byte literal, followed by repeated `has?` calls for that same key. Rebuilding the query from a literal costs 2,048 text bytes each time. The REPL and direct Wasm allow 2,047 such lookups after insertion. An ordinary Rust-backed Wasm export has no separate text meter and reaches the map limit at 3,854. Copying the stored key with `key-at` instead costs 1,024 text bytes and two additional sequence units. All three complete 3,449 lookups that way. The [REPL test](../../tests/maps.rs) checks which budget fails first.
