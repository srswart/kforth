# Five experiments before Phases 16–20

These experiments use **knotforth v0.12.0 with Phase 15 complete**. They establish what works today. Each final question asks how a planned feature should behave. The proposed features have no new syntax to learn yet.

Run shell commands from the repository root with the [CLI installed](../development.md). For each Forth block, start a fresh `kforth repl` and submit one line at a time. The rightmost value is on top. The [roadmap](../roadmap.md#phase-16) links all 33 advances.

## Direct Wasm

**Phase 16 · [ADV-BACKEND-007](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-007.md)**

The checker sees two possible paths. The running program takes one. Predict which submission fails and what the last line prints.

```forth
0 IF 1 0 / ELSE 42 THEN
1 IF 1 0 / ELSE 42 THEN
.s
```

In a shell, compare the checker with the current direct compiler.

```sh
kforth check examples/guard.kf
kforth build examples/guard.kf --target wasm-direct
```

<details>
<summary>Trace and evidence</summary>

The first `IF` consumes 0 and runs the false arm, leaving `[ 42 ]`. The next `IF` consumes 1 and reaches division by zero. The failed submission leaves the earlier 42 intact. Both arms have an integer result type, so the checker can accept the definition without evaluating the division.

The [guard example](../../examples/guard.kf) checks successfully. The Phase 15 direct compiler reports an unsupported `If` in `share`. With [Phase 16 conditional support](phase-16.md), the same build succeeds. The Rust-backed `--target wasm` module already returns 0, 25 and −20 for arguments 0, 4 and −5.

**For Phase 16**, why would computing both arms and selecting a result afterward fail the first submission?

</details>

## Browser compiler

**Phase 17 · [ADV-WEB-015](../../arrive/systems/081-freecast-core/advances/ADV-WEB-015.md)**

A session has history. A file compilation has a particular set of inputs. Predict whether the last call can still use the definition and value from the first two lines.

```forth
: square ( i32 -- i32 ) dup * ;
3 4 + square
: broken ( -- i32 ) 1 + ;
square
```

<details>
<summary>Trace and evidence</summary>

`3 4 +` gives 7. `square` duplicates it and multiplies, leaving 49. The checker gives `broken` only the inputs in its signature. Its `+` finds one integer where it needs two. The rejected definition changes nothing. The final `square` computes 49 × 49 and leaves 2,401.

For comparison, `kforth build examples/math.kf --target wasm-direct` produces a module whose own `calculate(3,4)` returns 49 in a fresh instance. [math.kf](../../examples/math.kf) supplies its own definition of `square`.

**For Phase 17**, what should Compile report if the editor calls a word that exists only in the console?

</details>

## Standard library

**Phase 18 · [ADV-STDLIB-003](../../arrive/systems/081-freecast-core/advances/ADV-STDLIB-003.md)**

A Forth programmer might expect `dup` to copy any stack item. In knotforth the item can represent the sole right to use a resource. Predict the byte count and the stack after the rejected line.

```forth
"é" string & len
drop dup
.s
drop & len nip
```

<details>
<summary>Trace and evidence</summary>

The UTF-8 encoding takes two bytes. `len` consumes the shared loan, leaving `[ String("é"), 2 ]`. The next line tries to remove the integer and duplicate the owner. The checker rejects `dup` and the whole submission is discarded, so `.s` still shows both entries.

The final line drops 2 and borrows the string again. After `len` the loan has ended. `nip` releases the owner below the count and leaves `[ 2 ]`. See the [loan rules](../tech-direction/prototype-contract.md#source-and-stack-rules).

**For Phase 18**, if an owned string moves into a sequence, which operation could safely give the caller a second independent string?

</details>

## Packages

**Phase 19 · [ADV-PACKAGES-002](../../arrive/systems/081-freecast-core/advances/ADV-PACKAGES-002.md)**

Both [Double](../../examples/library/double.kf) and [Triple](../../examples/library/triple.kf) use [Base](../../examples/library/base.kf). Predict the missing dependency, then inspect the arithmetic in [combined](../../examples/library/combined.kf) and [difference](../../examples/library/difference.kf).

```sh
kforth check examples/library/combined.kf --lib examples/library/triple.kf --lib examples/library/double.kf
kforth check examples/library/combined.kf --lib examples/library/base.kf --lib examples/library/double.kf --lib examples/library/triple.kf
kforth check examples/library/difference.kf --lib examples/library/base.kf --lib examples/library/double.kf --lib examples/library/triple.kf
```

<details>
<summary>Trace and evidence</summary>

The first command reports `missing module: Double -> Base`. The loader visits supplied module names in a stable order even though Triple appeared first. Both complete commands check eight words, sharing one Base definition.

In `combined`, `4 dup Double::scale` leaves `[ 4, 8 ]`. After `swap Triple::scale` the stack is `[ 8, 12 ]`. Adding gives 20. The other caller subtracts 8 from 12, giving 4. Native builds with the same `--lib` arguments returned 20 and 4. A successful check alone cannot establish those results.

**For Phase 19**, what information would a lock file need to distinguish two different versions of Base on another laptop?

</details>

## Editor tools

**Phase 20 · [ADV-RUNTIME-009](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-009.md) and [ADV-TOOLING-001](../../arrive/systems/081-freecast-core/advances/ADV-TOOLING-001.md)**

Predict what a debugger should display just after `+`. Then use the checker in a shell to find two locations that an editor should highlight before execution.

```forth
9 4 >r 2 + r> *
```

```sh
kforth check tests/fixtures/loan-error.kf
```

<details>
<summary>Trace and evidence</summary>

| After | Data stack | Return stack |
| --- | --- | --- |
| `9 4` | `[ 9, 4 ]` | `[ ]` |
| `>r` | `[ 9 ]` | `[ 4 ]` |
| `2 +` | `[ 11 ]` | `[ 4 ]` |
| `r>` | `[ 11, 4 ]` | `[ ]` |
| `*` | `[ 44 ]` | `[ ]` |

The REPL returns 44. Check each intermediate row with `cargo run --locked --example debug`. In [Lesson 101](phase-20.md#101--where-did-the-4-go) each stop shows the state before the next operation. In the [rejected file](../../tests/fixtures/loan-error.kf), `drop` at line 4, column 5 would destroy an owner still borrowed at line 2, column 16. The checker reports both. The interpreter never starts.

**For Phase 20**, how should an editor present the two loan locations when there is no running frame to inspect?

</details>
