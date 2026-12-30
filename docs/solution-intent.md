# knotforth solution intent

**v0.12.0 prototype design** · [Project brief](project-brief.md) · [Roadmap](roadmap.md) · [Interactive sessions](tech-direction/repl-contract.md) · [Language and host contract](tech-direction/prototype-contract.md)

Treat the data stack as a compiler model of who owns each value. A word consumes its inputs and leaves only its declared outputs. Most operations on a resource take the owner and return it. A word that needs temporary access can consume a reference instead.

For example, `"Hi" string "!" append` leaves one owned string. The caller can immediately pass it to the next word. The alternative `"Hi" string &mut "!" push` leaves the same text while explicitly borrowing the original owner. Trying both forms lets us measure the cost of making borrowing visible.

## Compiler boundary

```text
.kf source
    → syntax     words, signatures and source locations
    → checker    virtual stacks and loans → checked instructions
    ├─ backend   Rust functions and target wrappers → Cargo → executable or .wasm
    ├─ direct    checked integer subset → validated browser .wasm
    └─ runtime   interpreted call frames → session → terminal or browser
```

The [ARRIVE system](../arrive/systems/081-freecast-core/system.yaml) represents one compiler. The Cargo workspace contains the main package and the portable image crate. The following interfaces describe responsibilities, leaving the Rust API open to refinement.

| Component | Responsibility and boundary |
| --- | --- |
| [core](../arrive/systems/081-freecast-core/components/core.yaml) | Parse CLI arguments, read files, call each stage, format diagnostics, isolate Cargo builds and report the resulting path. |
| [syntax](../arrive/systems/081-freecast-core/components/syntax.yaml) | Turn UTF-8 input into definitions and tokens with byte spans. Retain source spelling for errors. |
| [checker](../arrive/systems/081-freecast-core/components/checker.yaml) | Resolve names, simulate each word, enforce types and loan rules, and produce target-independent intermediate representation (IR). |
| [bindings](../arrive/systems/081-freecast-core/components/bindings.yaml) | Describe reviewed Rust operations and own the portable RGBA8 library and UTF-8 checksum wrapper. |
| [backend](../arrive/systems/081-freecast-core/components/backend.yaml) | Emit Rust for all three hosts or directly encode and validate a subset of browser Wasm. |
| [hosts](../arrive/systems/081-freecast-core/components/hosts.yaml) | Own examples, acceptance tests and host runners. Compare fresh artifacts against known answers. |
| [runtime](../arrive/systems/081-freecast-core/components/runtime.yaml) | Interpret checked instructions with per-call slots and execution limits. |
| [repl](../arrive/systems/081-freecast-core/components/repl.yaml) | Maintain session state and commit successful submissions. |
| [web](../arrive/systems/081-freecast-core/components/web.yaml) | Connect the browser editor, console and inspectors to the Wasm interpreter. |

Three additional components organize planned work. Their responsibilities describe proposed features.

| Component | Planned responsibility |
| --- | --- |
| [stdlib](../arrive/systems/081-freecast-core/components/stdlib.yaml) | Package opt-in knotforth words, typed sequences and maps with documented costs and ownership effects. |
| [packages](../arrive/systems/081-freecast-core/components/packages.yaml) | Extend the existing library loader with manifests, locked dependencies and offline bundles. |
| [tooling](../arrive/systems/081-freecast-core/components/tooling.yaml) | Present checked source locations, stack effects and interpreter stops through editor protocols. |

The syntax and checker modules take data in memory. They do not run Cargo or consult the filesystem. The compiler and interpreter consume the same instructions.

## How the stack enforces ownership

1. Begin a definition with one typed value ID per input. Simulate only its declared stack segment. Calls consume an ordered suffix, preserving any caller values below it.
2. Record each instruction with typed input and output IDs and its source span. A shuffle changes the order of IDs. A copy, clone or call result gets a fresh ID. A move consumes the old ID, even when the callee returns the same allocation.
3. [Track each loan](../src/checker/loans.rs) by owner ID and reference ID, independently of stack position. A reverse lookup finds the owner when a reference is consumed. Shared loans can coexist. An exclusive loan requires no active loan. Reject moves, destruction and conflicting access while a loan remains, reporting both the operation and the original borrow site.
4. Require the data stack to match the declared outputs exactly, the return stack to be empty and all local loans to have ended. Keep references local to built-ins for this experiment. No lifetime parameters or escaping references are needed.

On the Rust path, lower the IDs to distinct Rust locals. A shuffle emits no physical move. Use ordinary Rust borrows, explicit destruction for `drop` of an owner, and Rust scope cleanup on normal exits. Consuming a reference ends its use. Avoid generating a destructor call on a reference. A Rust borrow-check failure on an accepted program is a compiler defect to investigate.

## Portability and Rust integration

For Rust-backed targets, generate a disposable Cargo package per build. Keep word bodies identical across targets. Native and WASI commands separate printed bytes from the result of `main`. Browser callers invoke named exports directly and can read published UTF-8 through a pointer and length. The module owns its memory and requires no imports.

Each built-in needs a checked signature and a corresponding Rust implementation. For example, `push` consumes an exclusive string reference and a literal, calls `String::push_str` and returns nothing. Keep Rust implementation details out of the IR. Use compiler-assigned local names, validated export names and escaped literal data.

The [Rust binding contract](tech-direction/rust-bindings.md) connects typed operations to reviewed wrappers, target support, work budgets, failure policies and compiler-selected package dependencies. General source-level crate imports remain outside the prototype.

## Phase 5 · Rust image bindings

The [image resource contract](tech-direction/image-resources.md) defines a second owned type, `Image`. Its [bindings component](../arrive/systems/081-freecast-core/components/bindings.yaml) owns a local Rust library and a fixed vocabulary. The checker records the resource type of each loan. The interpreter calls the library directly, and the backend embeds the same trusted source in offline image programs. The compiled host interface stays scalar.

Only the interactive browser adapter transfers raw pixels. The canvas reads the highest image on the committed stack. This keeps drawing outside tentative execution and preserves the visible image when a later word fails. The [trial results](tech-direction/image-resources.md#local-trial-results) include the cost of a snapshot copy and preview transfer.

## Phase 6A · Forth stack words

The [scanner](../src/syntax/mod.rs) distinguishes a required signature from a comment by its position. The dictionary uses ASCII case folding for lookup and retains source spelling for diagnostics, display and Wasm exports.

Each new shuffle tells the [checker](../src/checker/mod.rs) which input IDs to keep in which order, which to copy and which to discard. Only copied positions must hold integers, locations or literal text. Discard order matters. In `sample & 2drop` the reference ends before the owner is destroyed. Inserting `swap` makes the owner the first item to drop and checking fails.

`depth` counts the whole live data stack. The interpreter and generated Rust use the number of values below a call's inputs plus the height in the current word. The checker propagates `needs_depth` through calls to earlier words. Only affected internal Rust functions receive a hidden height argument. Host entry points start at zero and keep their declared integer signatures.

## Phase 6B · Integer arithmetic and flags

The [Phase 6 record](tech-direction/phase-6.md) links the language contract, advances and lessons. Each numeric primitive has checked integer inputs and a fixed output count. `/mod` and `*/mod` allocate two result IDs. Both the interpreter and generated Rust use [the same division routine](../src/runtime/division.rs) to compute remainder and quotient in that order. The generator embeds this helper only in programs that need division.

Comparisons yield 32-bit Forth masks. This preserves the scalar Wasm interface and lets users combine predicates with ordinary bit operations. The checker resolves `invert` using the top type so integer programs avoid linking the image library. The existing image binding still requires an exclusive loan.

## Phase 6C · Conditional execution

The [parser](../src/syntax/mod.rs) groups each conditional with its own delimiter spans. The [checker](../src/checker/mod.rs) removes one integer and checks each arm from the remaining virtual stack. The arms share an ID counter so independently created values cannot accidentally compare equal. A missing `ELSE` is an empty false arm.

The checked instructions form a flat sequence. An `If` instruction points to the start of the false arm. An `Else` instruction marks the true exit even when the source omitted the marker. A `Then` instruction marks the false exit. Both exits specify which values supply fresh IDs for differing stack positions. [Live loans](../src/checker/loans.rs) retain the same reference and owner IDs and stack positions at both exits.

The interpreter jumps directly to the selected instructions and transfers the results into their slots. A skipped arm can leave holes in the ID sequence. Generated Rust binds the result of an `if` expression to a tuple when needed. A branch keeps the surrounding call frame, so `depth` still sees the caller’s stack prefix. [Lesson 16](learning/phase-6c.md#16-how-does-the-next-word-find-its-input) follows one example through both engines.

## Phase 6D · Structured loops and a checked return stack

The [return stack](tech-direction/prototype-contract.md#phase-6d-return-stack) is a second list of typed value IDs in the checker. Moving a value between lists preserves its identity, so a loan on one stack still constrains the owner on the other. Every definition and prompt expression balances its own saved values. This keeps call control private and makes saved values independent of a caller's stack.

The [two loop forms](tech-direction/prototype-contract.md#phase-6d-loops) share three instructions. `Begin` identifies the loop, `LoopTest` consumes a flag and records the exit values, and `Repeat` transfers changed values back to their entry slots. The checker compares both stacks and the outstanding loans on the repeating path. The path out gets the post-test values. Fresh IDs for changed results let an enclosing conditional distinguish the new values from the originals.

The interpreter reuses the frame and charges for tests and jumps even in an empty loop. Generated Rust uses a `loop` expression with simultaneous moves and a `break` result. A source program can exchange two images without cloning either. The REPL limits work to 100,000 instructions per submission. Compiled programs need a terminating condition or a host limit. [Lessons 17–20](learning/phase-6d.md) trace both engines.

## Phase 6E · Console output and the first library

The [formatter](../src/runtime/output.rs) defines signed decimal spelling, scalar validation, LF and an 8 KiB output limit. The interpreter stages text with tentative values. The session checks all retained resources before making that text visible. In generated Rust, the outer wrapper publishes text only when the program returns. The [host contract](tech-direction/prototype-contract.md#phase-6e-output) describes command streams and the Wasm getters.

`space` and `spaces` are ordinary private definitions in [standard.kf](../src/checker/standard.kf). The checker validates this embedded source once and uses its checked definitions before processing the user's dictionary. It checks calls using the same rules as ordinary words, then places user words first in the linked table and updates call indices. This preserves existing source order, generated names, word counts and diagnostic coordinates. An unused library adds no code to a standalone program.

The [lessons](learning/phase-6e.md) include a failed print, a whitespace error that leaves the numeric result correct and the lifetime of output after a Wasm trap.

## Phase 7 · Typed storage and ownership

The [storage contract](tech-direction/storage.md) separates copyable locations from owned values. A constant pushes a literal. A variable pushes a typed cell that only `@` and `!` can read and write. A named buffer can move out of a slot, take ordinary checked loans on the stack and move back in. Vacancy and bounds depend on runtime state. Ownership, operand types and loan conflicts are checked before execution.

The [shared storage implementation](../src/runtime/storage.rs) snapshots buffer allocations by reference and detaches bytes before a tentative write. Explicit `clone` always makes an independent copy. The interpreter and generated Rust both count occupied slots when committing. Interactive stacks can also retain owners. The [backend](../src/backend/mod.rs) threads the store through private functions and keeps the public integer interface. Generated functions propagate errors to the boundary so that temporary owners are released before a Wasm trap. No Rust compiler runs in the playground.

## Phase 8 · Dictionary extension and staging

A [defining word](tech-direction/prototype-contract.md#phase-8-defining-words) has a single checked body and an integer placeholder. [Specialization](../src/checker/dictionary.rs) copies typed instructions and substitutes the captured integer. The result retains the template and invocation locations. This first form deliberately leaves arbitrary source rewriting and general Forth defining machinery outside the language.

An [execution token](tech-direction/prototype-contract.md#phase-8-execution-tokens) distinguishes the chosen word from its stack effect. An earlier word represents each distinct effect within one dictionary. This allows two different targets to meet at a branch without weakening type checks. Each token is local to a word body or interactive stack. The compiler can therefore emit a closed dispatch over compatible local quotations. Runtime calls reuse the same frame, depth and move rules as direct calls.

A [staged expression](../src/checker/stage.rs) goes through normal stack checking, then a separate inspection of every call and quotation. The interpreter evaluates approved instructions with empty stacks, private storage and a shared instruction allowance. In the browser the Wasm interpreter performs this step locally. The compiler emits only the captured integer in the specialized body. Successful captures remain valid while the retained source prefix is immutable. Replacing the dictionary discards both tokens and cached values.

The [Phase 10 extensions](tech-direction/compile-time-programming.md) build on this evaluator.

## Phase 9 · Expanded Rust crate integration

The [registry](../src/bindings/mod.rs) supplies typed effects to checking and dictionary help. Interpreted and generated code share the [checksum wrapper](../src/bindings/crc32.rs). The checker consumes a shared string loan and leaves the owner available. Only the runtime can inspect the bytes.

The [package scan](../src/backend/dependencies.rs) sees every emitted body including quoted helpers. An independent lockfile pins registry dependencies in generated workspaces. The [driver](../src/driver/build/mod.rs) builds offline after preparation. The standalone playground already contains all approved bindings.

## Phase 10 · Advanced compile-time programming

The [stage evaluator](../src/checker/stage.rs) caches ordered groups of integers for constants and templates. A code capture is checked in a separate frame at its invocation site. [Private helpers](../src/checker/quotation.rs) implement splices. Before execution the checker places public definitions first and relocates the hidden targets, preserving execution tokens already held by the prompt.

A compiler word has a declared stack effect and explicit emission actions. The [body checker](../src/checker/mod.rs) resolves its targets up front and replays their operations at each use with fresh result IDs. Templates and compiler recipes are excluded from code generation and dependency selection. Only emitted instructions determine the required runtime.

## Phase 11 · User-defined types and generic words

Each [record declaration](../src/syntax/records.rs) supplies a constructor, a nominal type and an ordered list of fields. The [checker](../src/checker/records.rs) resolves field operations against the constructor. The REPL keeps projection help separate from user word indices so a saved execution token keeps its target. Generated Rust uses a distinct tuple struct for each record. The interpreter retains nested values and applies the existing resource limits to their contents.

The [generic checker](../src/checker/generic.rs) binds parameters to concrete inputs and checks the body in a fresh frame. It reserves private function indices after public declarations and quotation helpers. The linker relocates those calls with the rest of the dictionary. The compiler and interpreter both consume checked concrete functions. See [lessons 41–44](learning/phase-11.md).

## Phase 12 · Modules, namespaces and reusable libraries

[Namespace lookup](../src/syntax/modules.rs) records module boundaries and the source offset of each import. A generic body can be checked later in a different caller's context. Looking up a name at the original token preserves the defining module's access to its private helpers. [The checker](../src/checker/names.rs) translates the qualified key to a dictionary index. The index is relocated along with earlier execution tokens, field accesses and calls. Named records retain the module in their type identity and in generated Rust type names.

[The loader](../src/libraries.rs) receives source text from its host. A library declares its identity in its header. An iterative depth-first walk records unfinished dependencies and completed modules separately. It emits each module once and keeps a table of source boundaries for diagnostics. The same ordered source goes to the compiler or to a fresh candidate [session](../src/repl/mod.rs). Only a successful run replaces the current session. No runtime module search or dynamic loading is needed.

## Phase 12A · Safe concurrency

The [worker checker](../src/checker/workers.rs) follows value IDs back to the actual quotes. It then visits resolved calls, including private module words, and rejects unapproved effects. Record transfer eligibility is computed as fields are declared. [The interpreters](../src/runtime/worker.rs) detach the data into an owned tree. Generated Rust moves its concrete types directly. The native compiler checks that the Rust closure and result satisfy `Send`.

[Task budgets](../src/runtime/tasks.rs) and [channel scheduling](../src/runtime/channel.rs) are shared with the generated program. A handle and either channel endpoint live only in the creating frame. One pending message can wait behind a full slot. Ownership makes the wait relationships small enough to detect deadlock locally. The browser uses [bounded transaction replay](tech-direction/safe-concurrency.md#browser-resumption) so the Wasm binary can still run without imports.

## Phase 13 · Browser interaction

The [controls adapter](../web/controls.js) owns the DOM objects and the event queue. The [Wasm session](../src/repl/mod.rs) owns the checked token for each event and a tentative view. A successful event commits that view with storage. The [browser contract](tech-direction/browser-controls.md) explains how a worker can compute a number while the parent retains exclusive access to the page. The [grid library](../examples/grid.kf) has no UI dependencies.

## Phase 14 · Evaluating generated programs

The [scorer](../tests/evaluation/score.py) uses the existing import-free Wasm module. A fresh instance bounds each private test and isolates the dictionary. The [trial runner](../tests/evaluation/trial.py) constructs a model prompt from visible fields only. It obtains any checker diagnostic by submitting the original definition without a probe. The [trial report](evaluations/phase-14.md) separates first answers, independent reviews and checker-assisted attempts. This work evaluates the existing language revision.

## Phase 14A · A matched comparison

The [comparison runner](../tests/evaluation/compare.py) reuses the definition scorer, reference prompt and inference adapter. It pairs the same new task across two model sizes with and without an executable [lesson](../tests/evaluation/primer.json). Correctness and checker acceptance are reported independently. Count gains and losses on the same task before interpreting a difference in totals. See the [design](tech-direction/model-comparison.md).

## Phase 15 · Direct Wasm experiment

The [direct emitter](../src/backend/direct.rs) takes checked instructions, maps integer values to Wasm locals and validates the completed module before publishing it. Unsupported operations produce a diagnostic. The [paired measurements](evaluations/phase-15.md) justify testing more language features while keeping the existing Rust path available for comparison.

## Delivery and review

The [roadmap](roadmap.md) links the objectives through Phase 20E to individual advances and their acceptance checks. [Phase 12A](roadmap.md#phase-12a) places [safe concurrency](tech-direction/safe-concurrency.md) after modules so the checker can inspect worker access to state before browser events use tasks. The [implementation plan](../arrive/implementation-plan.yaml) records dependencies and status. The [CFUNote workflow](development.md#cfunote) and [learning guide](learning/README.md) apply throughout.

### Implemented through Phase 15

| Phase | Advances in order | Exit condition |
| --- | --- | --- |
| Check source | [CLI](../arrive/systems/081-freecast-core/advances/ADV-CORE-001.md) → [Parser](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-001.md) → [Stack checker](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-001.md) | Check the math example and reject a broken definition without launching Cargo. |
| Run arithmetic | [Rust generation](../arrive/systems/081-freecast-core/advances/ADV-BACKEND-001.md) → [Cargo builds](../arrive/systems/081-freecast-core/advances/ADV-CORE-002.md) → [Host tests](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-001.md) | Get 49 on every host and demonstrate that the test fails for an incorrect result. |
| Exercise ownership | [Moves and clones](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-002.md) → [Borrow checking](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-003.md) | Get 4 on every host and reject the invalid [ownership examples](tech-direction/prototype-contract.md#acceptance-cases) before code generation. |
| Interact with a session | [Prompt checks](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-004.md) → [Interpreter](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-001.md) → [Session](../arrive/systems/081-freecast-core/advances/ADV-REPL-001.md) → [Terminal](../arrive/systems/081-freecast-core/advances/ADV-REPL-002.md) and [Wasm bridge](../arrive/systems/081-freecast-core/advances/ADV-WEB-001.md) → [Playground](../arrive/systems/081-freecast-core/advances/ADV-WEB-002.md) → [Parity](../arrive/systems/081-freecast-core/advances/ADV-HOSTS-002.md) | Both REPLs reproduce the compiled examples and preserve state after a rejected submission. |
| Edit an image | [Library, checker, execution paths, preview and verification](tech-direction/image-resources.md#delivery-order) | Return 178 on all five paths and keep the prior picture after a failed edit. |
| Use Forth stack words | [Syntax](../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-002.md) → [Checked operations](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-006.md) → [Playground and lessons](../arrive/systems/081-freecast-core/advances/ADV-WEB-005.md) | Return 13726 on all five paths, verify each export and reject a borrowed owner dropped before its reference. |
| Compute with Forth cells | [Arithmetic](../arrive/systems/081-freecast-core/advances/ADV-CHECKER-007.md) → [Flags](../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-003.md) → [Playground and lessons](../arrive/systems/081-freecast-core/advances/ADV-WEB-006.md) | Return 205255 on all five paths, check boundary values and exercise runtime errors. |
| Choose a branch | [Parser, checker, interpreter, Rust generation and playground](roadmap.md#phase-6c) | Return 5 for the guard example and 937 for the branch fixture. Verify skipped traps, live loan diagnostics and rollback. |
| Repeat a calculation | [Saved values, loop checks, execution and playground](roadmap.md#phase-6d) | Return 10 for the sum example and 536 for the loop fixture. Reject mismatched stacks and recover from a runaway prompt. |
| Print and format | [Session output, host adapters and shared library](roadmap.md#phase-6e) | Compare exact UTF-8 and the integer result on five paths, reject a name collision and verify recovery after failed writes. |
| Manage typed storage | [Cells, buffers, transactions and inspection](roadmap.md#phase-7) | Verify the checksum, byte order, bounds, memory limits and isolation between instances. |
| Generate and select words | [Templates, tokens, staging and inspection](roadmap.md#phase-8) | Check independent captures, compatible dispatch, rejected side effects, source locations and rollback on all five execution paths. |
| Call reviewed Rust libraries | [Registry, package locks, checksum and host controls](roadmap.md#phase-9) | Match independent CRC results on all five paths, preserve the owner and reject unapproved calls. |
| Extend compilation | [Constants, captures, helpers, compiler words and inspection](roadmap.md#phase-10) | Verify 42, asymmetric inputs, expansion limits and rollback on all five paths. |
| Define types and generic words | [Records and concrete calls](roadmap.md#phase-11) | Return 37 and 42, reject illegal field moves and verify type-specific checks across five paths. |
| Reuse modules | [Visibility and source loading](roadmap.md#phase-12) | Run both library callers on five paths, diagnose ambiguous names and cyclic imports, then execute a saved token after a failed load. |
| Run isolated tasks | [Eligibility, lifetimes, executors, channels and controls](roadmap.md#phase-12a) | Verify 500 and −300 across hosts, distinguish transfer from copying and recover from a blocked sender or failed child. |
| Respond to page events | [Typed controls and canvas graphics](roadmap.md#phase-13) | Verify the portable grid calculation, inspect actual pixels, reject a partial frame and discard stale events on reset. |
| Evaluate a small model | [Scorer controls and private trial](roadmap.md#phase-14) | Distinguish accepted code from correct behavior and replay the full tally without invoking the model. |
| Measure transfer from examples | [Model size and worked examples](roadmap.md#phase-14a) | Verify the lesson and measure paired changes on the same tasks for both model sizes. |
| Measure direct Wasm | [Benchmark and experimental emitter](roadmap.md#phase-15) | Check independent integer and trap cases, then compare matched builds, sizes and calls. |

### Phase 16 results and implementation through Phase 20

The first advance adds integer conditionals to the direct emitter. It uses an empty Wasm block signature and writes each selected result into a local assigned by `Body::conditional`. That gives the next instruction a single location for each changed value, including values on the return stack. [Lesson 71](learning/phase-16.md) walks through both paths.

The second advance uses a Wasm block for the exit and a loop for the next iteration. Transfers back to the header read all sources before writing any destination. A private argument carries the caller's data depth through words that need it. Host wrappers pass zero and keep the original export signatures. [Lesson 72](learning/phase-16.md#72--what-survives-one-more-iteration) traces a swap and a nested call.

The third advance separates checked word IDs from Wasm function indices. Compile-time definitions have no runtime function. Generated bodies, quotation helpers and concrete integer specializations get indices before any call is lowered. Both backends use the same list of compatible targets quoted in the current body. [Lesson 73](learning/phase-16.md#73--which-word-does-execute-call) shows how a token selects one of those targets.

The fourth advance gives each direct Wasm instance with output a bounded byte buffer. Only the public wrapper starts and finishes a call. A trap skips publication, so the two getters stay at zero until another call succeeds with text. [Lesson 74](learning/phase-16.md#74--when-does-output-become-visible) traces the result and bytes independently.

The fifth advance gives each instance its own [cells and owned buffers](tech-direction/storage.md#direct-wasm-transactions). Calls stage a table of locations and copy retained bytes on first write. On success, the compiler-generated code packs the live buffers into an inactive snapshot before switching to it and publishing output. [Lesson 75](learning/phase-16.md#75--what-survives-a-failed-write) traces two writes where the second traps.

The sixth advance moves owned UTF-8 strings through private calls. The checker decides when a loan ends. Direct Wasm can then reuse one stable handle for the owner and its temporary loans, even when the bytes move. [Lesson 76](learning/phase-16.md#76--what-moves-when-a-string-grows) tests clone independence and records a remaining difference between backends at the 4 MiB text limit.

The seventh advance represents nested records in private locals. A record occupies one logical stack position regardless of its field count. The checker specializes generic words by concrete input type and the direct backend reuses those checked bodies. [Lesson 77](learning/phase-16.md#77--how-many-stack-items-is-a-record) traces an integer pair and an owned string through a shared read and a consuming projection.

The eighth advance gives the seven [reviewed bindings](tech-direction/rust-bindings.md#direct-wasm-helpers) self-contained implementations. The direct compiler emits only the operations used in compiled bodies. [Lesson 78](learning/phase-16.md#78--what-crosses-the-binding-boundary) follows a shared string through a checksum and an image through a consuming filter, an exclusive mutation and a shared read.

The ninth advance runs [scoped tasks](tech-direction/safe-concurrency.md#direct-wasm-tasks) on a single Wasm thread. Each worker has its own stack frame. The parent holds a checked handle until it collects the result. [Lesson 79](learning/phase-16.md#79--when-is-a-task-finished) separates finishing the calculation from releasing the live slot.

The tenth advance gives each [direct Wasm channel](tech-direction/safe-concurrency.md#direct-wasm-channels) a single queue slot. A waiting send owns its message separately until the receiver takes the first one. [Lesson 80](learning/phase-16.md#80--when-can-a-send-finish) traces message order and shows why closing a receiver can have two different outcomes.

The eleventh advance checks [59 portable programs on both Wasm targets](evaluations/phase-16.md). The tests distinguish wrong answers, traps, stale output and skipped programs. They record nine expected differences caused by the direct work limits. [Lesson 81](learning/phase-16.md#81--can-two-compilers-agree-and-still-be-wrong) shows why matching results alone can hide a storage mistake.

The final advance [compared six programs](evaluations/phase-16-performance.md). Direct emission shortened the wait for a new build on all six. Startup ranges for existing modules overlapped on every program. Use direct emission for in-browser compilation in Phase 17. Keep the Rust reference, native default and both explicit Wasm targets.

| Phase | How to tell when it works |
| --- | --- |
| [16 · Direct Wasm](roadmap.md#phase-16) | Both routes pass the portable browser tests, including failures and recovery. See the [measured costs and target decision](evaluations/phase-16-performance.md). |
| [17 · Browser compiler](roadmap.md#phase-17) | Edit, compile and run offline, then open the saved module in an independent host. |
| [18 · Standard library](roadmap.md#phase-18) | Calculate a sum and frequency table across hosts. Reject an invalid move during traversal. |
| [19 · Packages](roadmap.md#phase-19) | Move two projects with a shared locked library to another machine and reproduce both answers offline. |
| [20 · Editor tools](roadmap.md#phase-20) | Repair a loan error, navigate to a library word and inspect both stacks while stepping through checked source. |

### Phase 17 · Browser compiler

The [first advance](../arrive/systems/081-freecast-core/advances/ADV-WEB-015.md) makes the direct compiler callable inside the existing browser engine. A compile request owns a snapshot of the root and its libraries. It produces a module with typed exports or a diagnostic in the original file. Independent buffers preserve live console input. The caller keeps a copy of successful bytes, so a later request cannot change a saved program.

The release engine grew from 779,371 to 1,379,670 bytes of uncompressed Wasm in this build. The original [compiler API](tech-direction/repl-contract.md#browser-compiler) remains synchronous for direct callers. The [editor](../arrive/systems/081-freecast-core/advances/ADV-WEB-016.md) now distinguishes a project revision from an individual compile attempt. A newer attempt supersedes an older one even when the text is identical. Retiring a result prevents stale publication.

The playground now uses [cancellable workers](tech-direction/repl-contract.md#isolated-compilation-and-calls) for compilation and export calls. The REPL can continue while a worker runs. Each job has a parent timer and a disposable instance. A stopped call leaves the compiled bytes available for retry. A trap discards both the instance and its pending output. The interpreter and its existing task scheduler keep their separate state.

The [export caller](tech-direction/repl-contract.md#arguments-and-downloads) uses the compiler’s public signatures to collect signed integers in stack order. It shows output and return values separately. **Download Wasm** saves the compiled project, including unsaved library edits from the successful build. A source change immediately retires both actions. [Lesson 86](learning/phase-17.md#86--which-program-did-you-download) runs those bytes in Node.

The [offline checks](evaluations/phase-17.md) exercise both distributions with fresh profiles. The static site loads its assets before disconnection. The single HTML document must start offline. Each path must recover an earlier console definition after interrupting a compiled loop and produce the same module as a CLI build of the edited project.

### Phase 18 · Standard library

Keep `space` and `spaces` in the default vocabulary. Distribute [optional modules](tech-direction/standard-library.md) as inspectable knotforth source with the compiler and offline playground. The host supplies a source and `use:` controls visibility in each scope. The existing loader and checker enforce dependency order, privacy and stack effects for both bundled and local libraries.

[Numeric](../stdlib/numeric.kf) uses signed comparisons, a private helper and the checked return stack. Both Wasm routes compile the same definitions. The [example](../examples/clamp.kf) makes the host interface explicit with two root exports. Existing programs can keep a local `clamp`.

[Text and Bytes](tech-direction/standard-library.md#text-and-bytes) use a record to return the original and the result together. knotforth handles stack rearrangement, allocation of a slice and packaging of owners. The two primitives check UTF-8 boundaries and validate a bulk copy before changing the destination. This keeps binary operations independent of Unicode and leaves conflict detection with the loan checker.

[Sequences](tech-direction/standard-library.md#sequences) combine a declaration for a single element type with ordinary library words. An exclusive loan leaves the collection on the caller's stack so a single-result `pop` can move the element out. Fixed capacity bounds the reservation. A separate work limit bounds repeated construction and removal. No element reference escapes a slot.

[Ordered maps](tech-direction/standard-library.md#ordered-maps) reuse bounded sequences of private key and value pairs. Linear search gives the interpreter, Rust and direct Wasm one predictable order and a measurable worst case. Membership is explicit so a table can store zero. A shared loan can copy a key or a copyable value. An exclusive loan can move a value out, including a record that owns strings.

[Collection algorithms](tech-direction/standard-library.md#collection-algorithms) use the same defining words available to callers. The checker validates the quoted step once when the caller builds a traversal. At run time each visit receives a copied integer and the fold also supplies its accumulator. The sequence stays with the loop. For owned text, moving tokens through a second sequence lets the frequency table visit the earliest token first. This preserves insertion order at the cost of a second reservation.

### Phase 19 · Local source packages

A [manifest](tech-direction/packages.md) ties a versioned package to specific source files. A dependency names its provider and the public modules it needs. The loader checks these claims across a supplied set before opening source files. It checks each header and every direct import against the owning package while file names and declaration locations are available. Once the host flattens those files into strings, the compiler sees module names and word visibility alone.

The parser takes text and has no filesystem dependencies. A separate local reader confines paths to a package directory. The inspector checks a supplied set. The [resolver](tech-direction/packages.md#dependency-resolution-and-locking) selects one compatible version per reachable package. Its lock records logical names, versions, edges, paths within each package and SHA-256 digests. A locked check admits only pinned versions. The host can assemble callers from the same verified bytes without reopening files.

The caller may import public modules of its direct roots. A shared dependency can supply code to both roots without exposing its modules to the caller. The existing library assembler orders those modules.

A [portable bundle](tech-direction/packages.md#portable-offline-bundles) carries those exact inputs to another host. The recipient checks the dependency graph against its own trusted lock and can keep the previous project if any entry fails. The caller travels in the same file and requires separate review. The [CLI](tech-direction/packages.md#locked-projects-in-the-cli) opens either an explicitly chosen local project or a bundle with a separate lock. The driver checks that snapshot before it selects an output directory. Two projects sharing one caller can build different versions without replacing each other’s results. A terminal session retains the module visibility rules for later submissions. The [offline playground](tech-direction/repl-contract.md#locked-browser-projects) uses the same Rust reader. The editor, live console and latest compiled module have separate lifetimes. Only successful verification can replace the editor files. Only a successful Run replaces the console. An edit invalidates the compiled result.

### Phase 20 · Editor integration

The [workspace](tech-direction/prototype-contract.md#editor-workspace-revisions) checks snapshots of unsaved text with the same parser, ownership rules and package visibility as a file check. It maps the offending token and related locations to the text an editor can display. A host can discard an obsolete report before showing anything. The native [language server](tech-direction/language-server.md) takes full and incremental changes over standard input, checks revisions on a worker and publishes diagnostics with links to loan or expansion sites. The same revision supplies visible completions, definition targets and the concrete ownership effect of a checked call. A partial edit may still expose its declared signature. The server reserves standard output for framed messages.

The [interpreter debugger](tech-direction/repl-contract.md#interpreter-debugging) pauses a single checked run. A client can inspect the values, loans and tentative writes that led to a stop without copying the program’s owners. Stepping and uninterrupted execution use the same instruction budget and publish results at the same commit point. [Lesson 101](learning/phase-20.md#101--where-did-the-4-go) demonstrates the host interface from a terminal.

The [debug adapter](tech-direction/debug-adapter.md) launches a fresh interpreter over standard streams. The editor chooses the files and decides when to run. A source breakpoint belongs to the loaded text. A frame or variable reference belongs to one stop. [Lesson 102](learning/phase-20.md#102--why-did-this-reference-expire) shows why continuing across a call invalidates the latter even when the file stays unchanged.

[Zed](tech-direction/zed.md) is the first editor client. Its Wasm extension connects the worktree to the installed language server and launches the checked debugger on request. Tree-sitter supplies token boundaries and coloring. The existing checker decides whether an edit respects ownership. [Lesson 103](learning/phase-20.md#103--why-did-the-debugger-stay-on-line-5) follows a loan across both protocols.

### Phase 20A · Test declarations

The checker produces a private plan of integer comparisons and expected runtime traps. The [interpreter](../src/runtime/assertions.rs) and [compiled runners](../src/driver/test.rs) share the comparison logic. A test file can omit `main` and exports. The [conformance report](evaluations/phase-20a.md) includes deliberately wrong answers and repeat runs after editing the same file.

### Phase 20B · Contracts and reproducible laws

Private checked clauses preserve the ordinary stack language. A precondition may borrow an owner briefly. A postcondition can compare a returned value with the original integer even after a loop. One versioned [law runner](../src/runtime/laws.rs) supplies tuples to all five paths. The interpreter, tests and editor test actions enforce checks. Release builds opt in with `--contracts=trap`. [Implementation and replay evidence](evaluations/phase-20b.md).

### Phases 20C–20E · Proposed synthesis

The [design review](tech-direction/specifications-and-synthesis.md) adds independently useful tests, private contract checks and reproducible laws before any proposal mechanism. A goal supplies one word’s specification. The checker still decides what the body may do. The new [synth component](../arrive/systems/081-freecast-core/components/synth.yaml) proposes and verifies candidates. Ordinary commands revalidate locked bodies offline, without invoking a proposer. Keep filesystem and model access outside the parser and checker.

The [evaluation protocol](tech-direction/synthesis-evaluation.md) separates cases shown to search, withheld gate cases and a human oracle. Measure accepted mistakes before deciding on coordinator and device support. Reserve Phase 21 for training on separate material.

### Design tradeoffs

Generating Rust gives us Cargo and a second type check at the cost of build latency. For [text.kf](../examples/text.kf), median build times were 221 ms for native, 219 ms for browser Wasm and 206 ms for WASI. Each measurement covered five invocations of the release `kforth build` command with fresh output directories on x86-64 Linux with rustc 1.100.1. These local figures exclude compiler installation and host execution.

None of the examples needed to return a borrowed view. A word that returns a slice of its input would need a way to associate the returned reference with the caller's owner. The prototype keeps borrows local until there is a concrete use case for that extra rule.
