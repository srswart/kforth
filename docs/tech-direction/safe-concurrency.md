# Safe concurrency in knotforth

**[Phase 12A](../roadmap.md#phase-12a) · Implemented in v0.11.0.** See the [stack effects](prototype-contract.md#phase-12a-tasks-and-channels), [runnable program](../../examples/tasks.kf) and [lessons 49–54](../learning/phase-12a.md).

## Why after modules

Phase 11 gives the checker enough information to inspect record fields and concrete generic arguments. Phase 12 resolves which word each call reaches, including private helpers that read module state. A safe worker needs both checks. Phase 13 can then use the task interface to run a calculation while the page still handles input.

For example, two words may both declare `( i32 -- i32 )`. One squares its input. The other adds a number from a mutable module variable. Only the first qualifies for a worker. Checking the signature alone misses the hidden read.

## Two tasks on one parent stack

The existing [execution token](prototype-contract.md#phase-8-execution-tokens) tells the checker what a word consumes and returns. A worker takes one input and returns one result. For a worker from A to B, `spawn` consumes A and the token, and produces one handle for B. Joining consumes that handle exactly once.

```forth
: square ( i32 -- i32 ) dup * ;
: total ( -- i32 )
    10 ' square spawn
    20 ' square spawn
    join swap join + ;
```

Here `h10` and `h20` denote distinct task handles. The rightmost item is on top. Each child has private data and return stacks.

| Step | Parent stack | What the parent knows |
| --- | --- | --- |
| `10 ' square spawn` | `[ h10 ]` | The first task owes an integer. |
| `20 ' square spawn` | `[ h10, h20 ]` | Either task may finish first. |
| `join` | `[ h10, 400 ]` | The top handle selects the second result. |
| `swap join` | `[ 400, 100 ]` | Both children have been collected. |
| `+` | `[ 500 ]` | The scope can return. |

Addition hides a scheduling bug. To check which result belongs to which handle, replace the final `+` with `swap -`. The answer must be `100 − 400 = −300` under either completion order. A result of 300 exposes a reversal.

## What can cross the boundary

The [checker](../../src/checker/workers.rs) follows the token slot back to its quotes through copies, branch joins, saved values and loop edges. A retained token supplies its actual target ID. Two tokens can have the same effect while calling different code. From each candidate, the checker visits direct callees and all quotations in those callees, including private helpers and concrete generic instances. It conservatively rejects even an unused quotation of a forbidden helper inside a worker.

| Allowed | Rejected |
| --- | --- |
| `i32`, owned `String` and records whose fields all transfer | References, owners with outstanding loans, cells, buffers, images, raw literals and handles |
| Arithmetic, stack and control words, local string and record operations, local loans, pure calls and execution tokens | Session state, output, crate bindings, nested tasks, channel operations inside workers and compiler-only operations |

For example, `"hi" string & swap ' echo spawn` fails for `echo ( String -- String )`. The reference is still below its owner. Release the loan first. The checker decides whether data can move separately from whether it can be copied. The [interpreter](../../src/runtime/worker.rs) moves each string into an owned payload, copying it when another snapshot needs the original allocation. Rust checks `Send` on the closure and its result. Session-local reference counts, storage, and both stacks stay on their originating thread.

## Lifetimes and progress

The checker rejects duplication, silent drops, unbalanced paths and escape on both stacks. One handle can move into a channel, which then owns the obligation to collect it. A failed join fails the scope. Dropping an outstanding job cancels the budget and reaps its worker. Interactive failure discards tentative changes under the [rollback contract](repl-contract.md#execution-and-rollback).

The [scheduler](../../src/runtime/tasks.rs) allows eight simultaneous jobs and 64 starts per execution, including sends. The parent and children share 100,000 instruction steps and 4 MiB of text work. A further 1 MiB cumulative transfer limit counts text in task inputs, outputs and direct messages, including nested fields. Fixed-size values are bounded by the instruction, stack and record limits. Releasing a job frees its live slot. It never refunds work already performed. All these counters start fresh at the next interactive submission or generated entry into a program using tasks or channels.

### Direct Wasm tasks

[ADV-BACKEND-014](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-014.md) implements the zero-worker-permit path of the Rust runtime. Each `spawn` runs the selected worker synchronously to completion. This needs no threads, imports, shared memory or host scheduling. Long calls can occupy the browser thread. The [task-only example](../../tests/fixtures/direct-tasks.kf) isolates worker behavior. The [full example](../../examples/tasks.kf) adds channels.

1. The checker follows all possible worker targets and forbids a second use of a moved handle. The [emitter](../../src/backend/direct.rs) dispatches the actual token with a caller depth of zero. Private Wasm locals hold the worker's data and return values. Its input contributes one item to `depth`. No parent value below it is visible.
2. The [scheduler](../../src/backend/direct/tasks.rs) charges the input, reserves a start and a live slot, then charges the returned data. Only the live slot comes back at `join`. A completed task still occupies that slot. The [record layout](../../src/backend/direct/records.rs) gives a handle enough private locals to hold every leaf of its answer. The next worker may reuse the global area for extra fields immediately. Integer tasks alone require no linear memory.
3. The public wrapper resets the counters from the [runtime limits](../../src/runtime/tasks.rs). Internal calls, including calls to exported words, stay in the current scope. Each executed checked instruction consumes a step, including stack moves. The existing string meter charges literals, construction, growth, cloning and direct checksum reads. The separate transfer meter visits each owned string, including nested fields, once per crossing. A move can cost transfer bytes even when the descriptor stays at the same address.
4. A worker trap unwinds the whole call immediately. At that point no worker can continue independently. The caller loses all uncollected handles, tentative output and staged storage writes. The next host entry starts with fresh counters and reuses the temporary arena. Committed cells and buffers survive.

[Boundary tests](../../tests/fixtures/task-work.kf) exercise the ninth unjoined job, the 65th start, one extra step, two workers sharing text work, and a two-byte input or result after 1 MiB of transfers. See [Lesson 79](../learning/phase-16.md#79--when-is-a-task-finished).

### Capacity and closure

`channel` seeds one queue slot with an owner or the future result of a task. Its two endpoints stay in the creating frame. `send` moves the sender and the next message into a send operation. The operation can wait behind the slot without blocking a thread. A pending send owns its payload until a receive makes space. Joining the send returns the sender. At most one send can be outstanding per channel.

```forth
1 channel 2 send >r recv swap r> join close recv swap close
```

This leaves `[1,2]`. If a slot holds a running job, `recv` waits for its result. If it is empty, only the current frame could initiate a send. Waiting there or joining a blocked send before making space reports deadlock. Closing the sender allows the receiver to drain the slot. The next receive fails. Closing the receiver discards queued messages, collects their jobs and wakes a blocked send with a closed-peer error. A completed send stays joinable. See [channel tests](../../tests/channels.rs).

### Direct Wasm channels

[ADV-BACKEND-015](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-015.md) implements the [Rust channel transitions](../../src/runtime/channel.rs) in [the direct emitter](../../src/backend/direct/channels.rs). The checker keeps the two endpoints in one frame and prevents copies, outstanding loans at transfer, a second send on a busy sender and unconsumed handles. Each endpoint refers to the same private pipe. A send handle temporarily owns the sender.

| Operation | Effect in a successful call | When the operation fails |
| --- | --- | --- |
| `channel` | Seed the slot with one transferable value or task result. Return receiver then sender. | Invalid message types and outstanding loans fail checking. |
| `send` | Reserve one job ticket. Put the message in an empty slot or keep it in the waiting send. | The receiver has closed or the shared budget is exhausted. |
| `recv` | Move the slot into the caller. Collect its worker ticket if present. Move any waiting message and its tag into the slot immediately. | An empty slot means the sender has closed or no sender can run. |
| `join` on a send | Return the sender and release the send ticket. The receiver may already have taken either or both messages. | A waiting send still needs a receive, or receiver closure cancelled it. |
| `close` | A closed sender leaves the slot available to drain. A closed receiver discards both messages, releases their owners and worker tickets, and cancels only a waiting send. | A later send to a closed receiver fails. Joining an already completed send still works. |

A pipe uses one word to mark the first close. A second close recycles the block. Two tagged regions each fit the widest flattened message in the module. One holds the queued value. The other belongs to the sole pending send. A zero tag means empty, so zero is a valid payload. A worker tag carries the obligation to collect its job exactly once. `spawn` already paid for the result's text. A plain value pays for every nested string when moved into `channel` or `send`.

The host sees an immediate Wasm trap for deadlock or closed-peer errors. The REPL supplies distinct diagnostic text. No code polls the channel. A failed call discards uncommitted effects. The next public entry resets both the arena cursor and its free list, along with the shared task and transfer budgets. See [transition tests](../../tests/fixtures/direct-channels.kf), [failure and budget tests](../../tests/fixtures/channel-work.kf) and [Lesson 80](../learning/phase-16.md#80--when-can-a-send-finish).

## Browser resumption

1. The [adapter](../../src/web/mod.rs) tries the input on a candidate session. If a join needs a result, [the interpreter](../../src/runtime/remote.rs) returns the definition prefix and a batch of requests. The original session is unchanged.
2. The [host](../../web/engine.js) launches at most two workers at once. Each receives the compiled engine module, the checked dictionary source, the target index and plain data. A fresh instance checks the dictionary and decodes records by their declared field types. No DOM object or shared Wasm memory crosses this boundary.
3. The host matches the generation and job ID and replays from the same snapshot in spawn order. Each successful reply supplies its work counts. The parent charges them to the submission before using the typed result. Only the final attempt publishes changes. Reset invalidates the generation and terminates outstanding workers.
4. Missing Worker support, startup failure, a missing result, worker failure or a ten-second timeout selects cooperative execution from the original snapshot. Once eight results have been cached, further dependent batches also use this fallback. The replay and dictionary checks cost additional work. Independent worker instances enforce local limits while the parent enforces the total on replay. A failed child can be recomputed locally to report its error. A fallback can occupy the UI thread.

## Execution paths

| Path | Executor | Evidence |
| --- | --- | --- |
| Native binary and terminal REPL | At most two Rust workers per execution. `KFORTH_WORKERS=0` runs inline. With one or two slots, overflow runs inline. | `cargo test --lib overlap_and_select` gates two distinct thread IDs and forces both completion orders. The task suite also runs with a single slot. |
| Browser playground | Isolated Web Workers with bounded transaction replay | [Offline controls](../../tests/task_browser.py) hold two actual replies, verify input handling, inspect payloads, then test reset and startup failure. They establish isolation and responsiveness without measuring simultaneous CPU execution. |
| Direct Wasm | Inline workers and capacity-one channels | [Host tests](../../tests/hosts.py) compare both Wasm routes, including result order, exact limits and a retry on the same instance. |
| Synchronous browser API, Rust-backed browser Wasm and WASI Preview 1 | Cooperative execution | [Host tests](../../tests/hosts.py) and [REPL comparisons](../../tests/browser.py) check values and failure recovery. |

The portable oracles are 500, −300 for both subtraction paths and 34 for lengths 3 then 4. The reversed subtraction control must fail with +300. These tests measure correctness. They establish no speedup.
