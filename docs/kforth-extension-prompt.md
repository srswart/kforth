# knotforth extension request: Wasm boundary support for HTTP components

| | |
| --- | --- |
| Date | 2026-12-21 |
| From | The bowling score service project (`083-wasm-test`) |
| For | A session working in the knotforth repository |
| Related | [Project brief](brief.md), [Solution intent](solution-intent.md) |

Everything below the line is the prompt. Paste it as it stands.

---

I'd like to extend knotforth so that a knotforth program can be a wasmCloud HTTP
component on its own, without a hand-written host-language wrapper. This comes
from a downstream project that is the first real knotforth application, and it hit
the edge of what knotforth 0.12.0 can express at the Wasm boundary.

## The downstream project

A bowling score service, run locally with wasmCloud's `wash dev`. A caller sends
`POST /score` with `{"rolls":[10,7,3,...]}` and gets back
`{"score":167,"complete":true}`. wasmCloud's host is the HTTP server; it hands
each request to a component that exports `wasi:http/incoming-handler`.

Today the plan needs a Rust component to be that handler. It parses the JSON and
calls knotforth words `reset ( -- i32 )`, `roll ( i32 -- i32 )`, `score ( -- i32 )`
one roll at a time, because integers are all that can cross. The knotforth core
module is then wrapped with `wasm-tools component embed` / `component new` and
joined to the Rust handler with `wac plug`. The goal of this work is to make the
Rust piece unnecessary, in stages.

## What was observed in 0.12.0

All of this was run against the installed 0.12.0 CLI from a scratch project. It
is observation from outside, not a reading of the compiler.

- `export : f ( Buffer -- i32 )` and `export : f ( i32 -- Buffer )` are both
  refused: "only i32 values can cross an export boundary".
- Modules built with `--target wasm` and `--target wasm-direct` have an empty
  import section. They export the `export :` words, plus `memory` once the
  program uses variables.
- The REPL's `words` list shows no word for declaring a host import. I could not
  check the language contract, so if such a syntax exists, say so and skip that
  part.
- Build targets are `native`, `wasm`, `wasi` (Preview 1 command) and
  `wasm-direct`. None emits a component.
- Inside a program, `String` and `Buffer` work, with `string`, `append`, `push`,
  `len`, `utf8-prefix`, `b@`, `b!`, `bcopy`.

## What is missing, smallest first

Each stage is useful by itself, and each one shrinks the wrapper.

1. **Bytes across the export boundary.** An exported word should be able to take
   and return a `Buffer` or `String`. If the lowering follows the component
   model's canonical ABI for `list<u8>` and `string` (pointer and length, an
   exported `cabi_realloc`, a post-return hook for returned values), then
   `wasm-tools component new` can wrap the module directly against a WIT world.
   With this stage alone, the whole application moves into knotforth as one word,
   for example `handle ( Buffer -- Buffer )` taking the request body and
   returning the reply body. The wrapper becomes a generic byte pump.
   Ownership matters here: say who owns an incoming buffer and when a returned
   one is freed, and make the checker enforce it as it does elsewhere.

2. **Host imports.** A way to declare a function the host provides, with a
   module name, a function name and a checked stack effect, so that a knotforth
   word can call it. `i32`-only signatures first, then the same byte types as
   stage 1.

3. **A component target.** A build that takes a WIT world and produces a
   component, or at least a core module with the export and import names the
   canonical ABI expects (for example
   `wasi:http/incoming-handler@0.2.x#handle`), so no manual `embed` step is
   needed. Decide whether knotforth emits the component itself or documents the
   `wasm-tools` step.

4. **What `wasi:http` needs beyond bytes.** The handler receives resource
   handles (`incoming-request`, `response-outparam`), reads the body through
   `wasi:io/streams`, and builds a response with headers. That needs resource
   handles with own and borrow semantics and their drop calls, plus lowering for
   `result`, `option`, variants and lists of tuples, including results returned
   through a return pointer. This is the largest stage. It may be right to
   support only the subset `incoming-handler` needs, and to say so. This list is
   an estimate from knowledge of the interface, not from running anything;
   check it against the actual WIT before sizing the work.

5. **Text helpers the handler will want.** Parsing a decimal integer out of a
   buffer and formatting an integer into a `String`. `.` writes a number to
   output; I did not find a word that produces it as a value. Check the Text and
   Bytes modules before adding anything.

## What done looks like

For each stage, a small program in the repository's own tests that fails before
the change and passes after, on the interpreter and on the compiled targets the
stage applies to.

- Stage 1: an exported word that returns its input bytes reversed, built to
  Wasm, wrapped as a component with a one-function WIT world, and called from a
  host with a non-ASCII string. Use `é` so a byte-versus-character mistake
  shows.
- Stage 2: a program that imports `add ( i32 i32 -- i32 )` from the host and
  calls it, run under Node with the import supplied.
- Stages 3 and 4: a knotforth-only component that answers `GET /` with a fixed
  body under `wasmtime serve` or `wash dev`, then one that echoes a POST body.
- End state: the bowling service above with no Rust in it.

Existing programs must keep working unchanged. `i32`-only exports must still
build to the same module shape, because the downstream project relies on that
today.

## Constraints and things to decide

- `wasm-direct` supports a subset of the language. Say for each stage whether it
  covers `wasm`, `wasm-direct` or both, and why.
- Type checking and ownership are the point of knotforth. A boundary that lets an
  unchecked pointer through would be a step back, so prefer a narrower feature
  that the checker fully covers.
- Update `llm-guide.md` (the copy `kforth init` installs) for each stage that
  ships, with one worked example, because downstream agents learn the language
  from it.
- The three reference documents the guide links to under
  `srswart/freecast/docs/tech-direction/` returned 404 when fetched from the
  downstream machine. If they have moved or the repository is private, the guide
  needs another way to point at them.

## How to start

Before changing anything, read how exports are lowered today in both Wasm
backends and report back: what stage 1 would touch, whether the canonical ABI is
a reasonable fit for how `Buffer` and `String` are laid out in memory, and where
you would draw the line for stage 4. I'd like to agree the stage 1 design before
implementation starts. Stage 1 is the one the bowling project can use straight
away.
