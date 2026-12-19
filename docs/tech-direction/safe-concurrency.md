# Safe concurrency in kforth

**[Phase 12A](../roadmap.md#phase-12a) · Planned.** The current v0.10.0 runtime runs a session on one thread. All new word names and effects below are proposals.

## Why after modules

Phase 11 gives the checker enough information to inspect record fields and concrete generic arguments. Phase 12 resolves which word each call reaches, including private helpers that read module state. A safe worker needs both checks. Phase 13 can then use the task interface to run a calculation while the page still handles input.

For example, two words may both declare `( i32 -- i32 )`. One squares its input. The other adds a number from a mutable module variable. Only the first qualifies for the proposed initial worker model. Checking the signature alone misses the hidden read.

## Two tasks on one parent stack

The existing [execution token](prototype-contract.md#phase-8-execution-tokens) tells the checker what a word consumes and returns. Start with one input and one result. For a worker from A to B, `spawn` consumes A and the token, and produces one handle for B. Joining consumes that handle exactly once.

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

- Check both inputs and results. Start with integers, owned strings and records made entirely of permitted fields. Passing an owner moves it. Reject an owner with an active loan, a reference, a cell, a live DOM handle or an unclassified resource, even inside a record.
- For example, `"hi" string & swap ' echo spawn` must fail for an identity word `echo ( String -- String )`. After `swap` the reference is still below its owner. A shuffle does not release a loan.
- Prove that all possible worker targets and their callees use only permitted operations. Reject access to the parent’s storage, output, UI or compile-time state. Bind the selected definition to the same checked dictionary revision on every executor.
- Keep copy, transfer and simultaneous sharing distinct. Rust calls the latter two properties `Send` and `Sync`. The [interpreter](../../src/runtime/mod.rs) uses `Rc` for some values. Convert eligible values to independent owned payloads at the boundary, accounting for snapshot copies. Keep `Rc` and references to session memory local. Shared mutable memory and locks are outside this phase.

## Lifetimes and progress

A word that spawns a child owns its handle until a join. Track handles on both stacks through branches and loops. Reject duplication, silent drops, escape from the scope and paths that skip cleanup. A failed child cancels its siblings. On an interactive error, discard tentative changes under the [rollback contract](repl-contract.md#execution-and-rollback). On reset, cancel work and ignore late replies from the previous session.

Bound tasks, queued bytes and total work per scope. A child draws from the parent’s remaining submission budget. Typed channels move eligible messages through bounded queues. A full queue suspends a sender. Closing an endpoint or cancelling the scope wakes waiters. The scheduler needs to distinguish a closed cycle of waits from a worker that can still reply. Ownership alone cannot guarantee progress.

## Execution paths

| Path | Proposed executor | Verification |
| --- | --- | --- |
| Native binary and terminal REPL | Bounded Rust threads with a cooperative fallback | Force overlapping work on two workers and check progress with only one available. |
| Browser REPL | Isolated Wasm instances in Web Workers, with resumable host requests | Handle UI input during a wait. Reset during a task and reject its stale reply. Test offline and without workers. |
| Compiled browser Wasm and WASI Preview 1 | Cooperative execution for the existing synchronous interfaces | Preserve the [build and host contract](prototype-contract.md#build-and-host-contract) and compare values and failures. |

A cooperative run can establish correct task semantics. Only an observed overlap on separate workers establishes parallel execution. Keep those results separate in the host report.
