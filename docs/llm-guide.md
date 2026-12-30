# Building applications with knotforth 0.12.0

Give a coding agent this guide, the caller named in `kforth.project`, the relevant module interfaces, and a concrete acceptance test. State the target and whether a technique matters. For example, “choose an execution token and execute it twice” rules out two direct calls that happen to give the same result.

A useful first request is “In `main.kf`, write `byte-count ( String -- i32 )` for the native target. Count UTF-8 bytes. The empty string yields 0 and `é` yields 2. Add both assertions and run the project tests.” For a larger application, also include the signatures of the words being called and the host interface the program must satisfy.

## Start with one word

From the project root, run `kforth test --project .` to establish a baseline. A new starter uses `main.kf`. Here is a complete replacement for that file in a **scratch project**. It has both a command entry point and a browser export, so the same program exercises all four compilation targets.

```forth
: byte-count ( String -- i32 ) & len nip ;
export : square ( i32 -- i32 ) dup * ;
: main ( -- i32 ) -3 square ;

test: counts-and-squares
    T{ "é" string byte-count -> 2 }T
    T{ "" string byte-count -> 0 }T
    T{ -3 square -> 9 }T
    T{ 4 ' square execute -> 16 }T ;
```

Run `kforth check --project .`, then `kforth test --project .`. Expect four passing assertions. In `kforth repl --project .`, enter `main` for `[ 9 ]`. Use `words` to discover names and `see square` to inspect a definition. Keep top-level expressions in the REPL and executable file code inside definitions.

For interactive review, open `kforth cockpit --project .`. Use `/` for a word, Tab for pending goals and `e` for an isolated example. A proposal shows its exact body and verification results before session activation or publication.

## Text for application protocols

Write quoted JSON as `r#"{"score":42}"#`. The closing delimiter is `"#`; backslashes are literal. Use `string & utf8-bytes nip` to turn a literal into an owned Buffer. Use `& 1 utf8@` on an owned String to retain the owner and inspect its second UTF-8 byte. With the Bytes and Text modules supplied and imported, `from-text`, `first-difference`, `decimal` and `parse-decimal` implement byte-exact fixtures and signed decimal conversion. `parse-decimal` returns a record with the integer and a validity flag. `parse-decimal-result` returns `DecimalResult.Ok` with the integer or `DecimalResult.Err` with a typed syntax or range error. Use `Cursor` and `ReadResult` to carry a parser position together with its owned input. [Module contracts](tech-direction/standard-library.md#protocol-text-and-exact-bytes)

## Read and write stack effects

- Stack diagrams read from left to right, with the top at the right. In `( i32 i32 -- i32 )`, the two inputs are consumed and one integer is returned. The checker enforces the declared types and depth. Compare `dup *` with `dup dup *`: the latter leaves an extra integer and fails the signature check.
- Integer subtraction uses the second value minus the top value. Signed division truncates toward zero. Forth comparisons produce −1 for true and 0 for false; `if` consumes the flag. Both branches must agree on their resulting stack. Test asymmetric inputs, including negatives, to catch operand and sign mistakes.
- An owned `String` or `Buffer` cannot be copied with `dup`. In `byte-count`, `&` leaves the owner and a shared reference; `len` consumes that reference and leaves the byte count; `nip` removes the owner below it. The two-byte test catches character-count implementations. Use `&mut` for exclusive mutation. Try `"é" string dup` in a fresh terminal to see the ownership diagnostic.
- The return stack is separate. `>r` saves a value and `r>` restores it. A quoted word such as `' square` produces a typed execution token. `execute` consumes it and applies the word to the remaining stack. Writing `square` calls the word immediately.

## Reach for these features when the task calls for them

| Need | knotforth pattern |
| --- | --- |
| Structured data | `record: Point ( x i32 y i32 ) ;` defines a constructor and accessors. `3 7 Point Point.x` yields 3. Field access and unpacking (`Point.*`) have stack effects. Account for owned fields when consuming a record. |
| Optional values | Use `?i32`, `?String` or `?T` in signatures. Wrap a value with `some` and construct absence with a typed word such as `?String.None`. Consume both cases with `MATCH WHEN Some … WHEN None … ENDMATCH`. An option inherits the copy or move rule of its payload. `M.find` takes a shared map loan and a String key and returns an option for a copyable value. |
| Alternatives | `enum: Reply Value ( i32 ) Empty ( ) ;` declares two constructors. Consume a reply with `MATCH WHEN Reply.Value WHEN Reply.Empty 0 ENDMATCH`. Each variant must appear once. An owned payload makes the entire enum move-only. Direct Wasm currently accepts enums with copyable payloads. |
| Reuse across types | `generic: keep ( T -- T ) ;` preserves a value, including an owner. For namespaces, use `module:` … `;module`, declare public members with `pub`, and import with `use:`. Qualify a dependency word such as `Double::scale` when names overlap. |
| Collections and storage | The standard modules include Numeric, Text, Bytes, Sequences and Maps. For a standalone experiment, start `kforth repl --stdlib numeric`, enter `use: Numeric`, then `11 0 10 clamp` for `[ 10 ]`. Cells, variables and buffers provide explicit storage; use the actual word signatures for borrowing, indexed reads and writes. |
| Staging and concurrency | `[ 4 5 * ] constant base` computes 20 at compile time. `define:` and `make` generate checked words; `compiler:` and `postpone` build code at compilation. For tasks, `4 ' square spawn join` yields 16. Use the channel and ownership rules when passing values between tasks. |
| Stronger evidence | Use `test:` and `T{ actual -> expected }T` for examples; `-> trap` checks a runtime trap. Named inputs and results support `requires{` and `ensures{`; a `law:` exercises a property over generated inputs. Reproduce laws with `kforth test --project . --seed 42`. Tests enforce contracts; builds default to runtime contracts off. Use `--contracts=trap` when building to retain them. |

## Generate a word from intent

In the native REPL, declare the effect, a short description, the permitted vocabulary, and distinguishing examples. For instance:

```forth
goal: bump ( i32 -- i32 ) "Add one to the input." using: 1+
    T{ 4 bump -> 5 }T T{ -2 bump -> -1 }T ;
```

Enter `solve bump` for offline enumeration, or `.ai bump local` to use a configured and externally trusted model profile named `local`. The draft becomes callable after verification. Enter `4 bump` for `[ 5 ]`. For session-only definitions you want to keep, copy the checked word into your caller. For goals declared in project source, use `kforth solve --project . --offline` and retain the resulting `kforth.solve.lock`. Model configuration and credentials are separate; `kforth repl --help` describes profile selection.

## Build and exercise the intended target

`kforth build --project . --target TARGET` prints the artifact path. Use that path after a successful build. `kforth check` checks the program; running the artifact or its compiled tests verifies behavior on its host.

| Target | Artifact and entry point | Build and run requirements |
| --- | --- | --- |
| `native` (default) | Host executable; private `: main ( -- i32 )` supplies its printed result. | knotforth generates Rust and builds with Cargo and a native linker. Run the executable. |
| `wasm` | WebAssembly module for a browser or JavaScript host. Provide at least one `export :` word and call it by name. | Rust/Cargo with `wasm32-unknown-unknown`. Instantiate the module in JavaScript. |
| `arm64-linux-direct`, `x86_64-linux-direct` | Standalone ELF commands with the portable vocabulary and the native command/probe ABI. | Use the matching AArch64 or x86-64 GNU/Linux compiler kit, glibc development files and system C toolchain. Select the same target for `build` and `test`. Check architecture-specific qualification before distributing the executable. |
| `arm64-macos-direct` | Standalone Apple Silicon Mach-O from a private integer `main`. Supports the portable vocabulary, including specialized records and collections, execution tokens, image and checksum words, and native tasks and channels. | Build offline using the Apple Silicon kit and Apple Command Line Tools. Run the printed executable directly. The kit and emitted commands have been tested on macOS 27.3. Run assertions and seeded laws over supported words with `kforth test --project . --target arm64-macos-direct`. Add `--contracts=trap` to instrument builds. UI controls require a browser session. |
| `wasi` | WASI Preview 1 command; same private `main` convention as native. | Rust/Cargo with `wasm32-wasip1`. Run the artifact with `wasmtime run`. |
| `wasm-direct` | WebAssembly module emitted directly by knotforth; uses the browser export convention. | The installed CLI emits this artifact without Cargo. This experimental backend supports a subset of the language. Build and test the features your application uses. |

For the scratch program above, native and WASI print 9; calling the browser export `square(4)` returns 16. These shell examples use the actual path from each build:

```sh
app=$(kforth build --project .) && "$app"
wasi=$(kforth build --project . --target wasi) && wasmtime run "$wasi"
wasm=$(kforth build --project . --target wasm-direct) && \
  node -e 'WebAssembly.instantiate(require("fs").readFileSync(process.argv[1]), {}).then(({instance}) => console.log(instance.exports.square(4)))' "$wasm"
```

Substitute `--target wasm` in the last command to exercise Rust-backed browser Wasm. Install the Rust Wasm targets with `rustup target add wasm32-unknown-unknown wasm32-wasip1` when needed. For compiled assertions, pass `native`, `wasm`, `wasi`, `wasm-direct`, `arm64-macos-direct`, `arm64-linux-direct`, or `x86_64-linux-direct` to `kforth test --project . --target TARGET`. Omitting the target runs the interpreter; compiled browser tests use Node, and compiled WASI tests use Wasmtime.

## Export owned bytes or text

Both `wasm-direct` and `wasm` can copy owned `Buffer` and UTF-8 `String` values across a component interface. To try it, replace a scratch project's `main.kf` with this word:

```forth
export : echo-text ( String -- String ) ;
```

The empty body returns the input owner. Create `text.wit` in the same project:

```wit
package kforth:boundary;
world text { export echo-text: func(input: string) -> string; }
```

```sh
core=$(kforth build --project . --target wasm-direct) &&
  wasm-tools component embed text.wit "$core" -o embedded.wasm &&
  wasm-tools component new embedded.wasm -o component.wasm &&
  wasmtime run --invoke 'echo-text("é")' component.wasm
```

Expect `"é"`. Use WIT `list<u8>` for a knotforth `Buffer`; reversing the UTF-8 bytes of `é` produces `[169, 195]`, which is valid binary data. The component host handles allocation and post-return. For a raw core host, finish reading the result and call its `cabi_post_<word>` before the next export. Each exchanged value is bounded to 1 MiB. Owned signatures support up to 16 flat Wasm input parameters, counting two per owner and one per integer.

For a request handler, send the whole body to `handle ( Buffer -- Buffer )` in one call. On `wasm-direct`, an integer reader such as `status ( -- i32 ) code @` costs the same number of instructions as retained buffers grow. A possible writer still repacks all occupied named buffers on success, so sending one byte per writing call repeats that work.

Standalone `native`, native-direct and `wasi` commands default to unlimited instruction steps and cumulative task starts. Use `kforth build FILE --steps=100000` for an exact small command budget. The eight-live-job limit and resource limits still apply. Limits above 100,000 use worker-local credits and can report exhaustion with credits held by other running threads. REPL submissions, tests, laws and browser exports use their existing hosted policies. [Command budgets and exact boundaries](evaluations/command-budgets.md)

A compiled module with owned exports also meters execution. Each public call starts with 100,000 checked knotforth instructions shared by the word and its helpers. A 1 MiB Buffer can fit the ABI even when walking its contents byte by byte would exceed that allowance. For a run of bytes, use `bspan ( &Buffer &Buffer i32 -- i32 )`. Supply the data loan, a loan on a 256-byte class table, and the starting offset. A nonzero table entry selects that byte. The result is the first unselected offset or the length at EOF. Each byte inspected uses one unit of the existing 4 MiB buffer-work allowance. For JSON whitespace select exactly bytes 9, 10, 13 and 32. Test a padded valid input and a nearby nonmember such as byte 12.

## Keep project inputs reproducible

Read `kforth.project` to find the caller and declared packages. Paths in it are relative to the project directory. The starter's `kforth.lock` pins an empty dependency graph. Add a local manifest with `kforth project add . path/to/library.kfp`, then explicitly refresh the existing lock with `kforth project update .`. The compiler checks package pins on project reads. For a standalone file, attach a library with `--lib` or `--stdlib` and use its module in source.

For each feature, give the agent one worked example, one plausible wrong implementation, and a test that separates them. For the square word, `abs` passes at 0 and 1; the −3 assertion exposes it. Check the changed word, run its tests, then exercise the chosen target. Use `kforth COMMAND --help` to check option spelling against the installed CLI.

## Look up exact vocabulary

For tasks using an unfamiliar feature, give the agent the relevant section from the same knotforth revision as your CLI. A new project includes local copies of the [language contract](tech-direction/prototype-contract.md), [standard library reference](tech-direction/standard-library.md), and [guide to contracts, laws and goals](tech-direction/specifications-and-synthesis.md).
