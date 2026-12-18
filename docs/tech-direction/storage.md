# Typed storage in kforth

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

Each submission or compiled call has 4 MiB of buffer work. Allocation, explicit copying and detaching snapshot bytes on the first write each cost the full length. Repeated writes to an already private allocation have no further byte cost. Dropping a temporary does not refund work. The cap counts payload bytes, independently of the instruction, image and text limits.

Rename older user words called `buffer`, `b@` or `b!` before upgrading.
