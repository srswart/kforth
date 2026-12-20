# Standard library

## Selecting a module

[`space` and `spaces`](../../src/checker/standard.kf) are checked before user definitions in every project. Other standard modules are ordinary kforth source. To use [Numeric](../../stdlib/numeric.kf), supply its source once per project and put `use: Numeric` at the start of each scope that calls it. Even `Numeric::clamp` requires the import.

| Host | Supply the module |
| --- | --- |
| CLI | `kforth check examples/clamp.kf --stdlib numeric` or `kforth build examples/clamp.kf --target wasm-direct --stdlib numeric`. In the binary kit use `clamp.kf` in the top directory. |
| Terminal | Start `kforth repl --stdlib numeric` and enter `use: Numeric`. `clear` keeps the module and import. After `reset`, restart with the option to supply it again. |
| Offline playground | **Examples → Numeric helpers** opens the [caller](../../examples/clamp.kf) and its library. For an existing project use **Libraries → Add Numeric** and insert the import in the caller. **Run** loads the console. **Compile** builds a separate module for exported calls. |
| Embedded host | Pass the text returned by [`libraries::standard_module("numeric")`](../../src/libraries.rs) in the usual library list. JavaScript callers can supply the file text with their other [project libraries](repl-contract.md#project-libraries). |

The executable and the offline HTML each embed the same source at build time. The kit also includes editable copies. Use `--lib stdlib/numeric.kf` from the checkout or `--lib numeric.kf` from the kit to try edits. Other `--lib` files can accompany `--stdlib`. The playground appends Numeric to existing files and disables the button when a library named `numeric.kf` is attached. **Replace files** replaces the entire list. The standard module counts towards interactive source limits.

**Versioning.** Bundled modules follow the kforth release. There is no independent version selection or package lookup. Pin the compiler revision for reproducible development builds. To keep a particular source revision across upgrades, save the file with your project, select it explicitly and recheck with the new compiler. Changing an existing helper's effect or meaning is a compatibility change even if its name stays the same.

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

## Name inventory

Before adding a public word, check `words` in a fresh terminal, [the checker](../../src/checker/mod.rs) and [bindings](../../src/bindings/mod.rs). The following 88 builtins and seven binding names are reserved in this revision. `invert` also selects integer bit inversion for an i32.

| Group | Spellings |
| --- | --- |
| User interface | `ui-button ui-label ui-canvas marker! text! on-click on-point` |
| Tasks | `channel send recv close spawn join` |
| Execution and staging | `execute param splice` |
| Storage | `take-buffer buffer b@ b! @ !` |
| Output | `emit cr .` |
| Return stack | `>r r> r@` |
| Data stack | `dup swap drop over rot -rot nip tuck 2dup 2drop 2swap 2over depth` |
| Arithmetic | `+ * - 1+ 1- 2+ 2- negate abs 2* 2/ min max / mod /mod */ */mod` |
| Comparisons and flags | `= 0= <> 0<> < 0< > 0> <= 0<= >= 0>= true false u< u> within` |
| Bitwise | `and or xor lshift rshift` |
| Ownership and strings | `string clone append & &mut push len` |
| Bindings | `sample grayscale invert width height red crc32` |

- [Local names](../../src/syntax/mod.rs) consist of printable non-space ASCII excluding `: ; ( ) " \`. Signed and unsigned decimal literals and `--` are unavailable. This excludes spellings such as `module: use: generic: record: compiler: captures( code( define:`.
- Control words `if else then begin while repeat until` and checker names `export image str i32 variable constant buffer: make ' [ ] { }` are reserved. The two default words already occupy `space spaces`. The program entry `main` must be private with effect `( -- i32 )`. Record types also exclude `buffer string i32 image str`.
- The console interprets commands such as `.s help words clear reset see exit quit` in command position. Keep new names distinct from these commands.
- For portable exports avoid the `__` prefix and the [linker names](../../src/backend/mod.rs) `memory _start _initialize memcpy memset memmove memcmp abort malloc free realloc calloc rust_eh_personality`.
