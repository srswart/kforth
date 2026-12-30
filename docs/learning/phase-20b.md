# Phase 20B · Contracts and laws

Use a fresh `kforth repl` for each block or reset the playground console. Enter one line at a time. The rightmost value is on top. For file exercises use the [complete example](../../examples/contracts.kf) with the [five runners](../development.md#run-knotforth-tests). Predict the next stack or the first failing token before opening each answer.

## 111 · When does a name become a slot?

[ADV-SYNTAX-009](../../arrive/systems/081-freecast-core/advances/ADV-SYNTAX-009.md)

```forth
: next ( x i32 -- r i32 )
    ensures{ r x
        1+ = }
    1+ ;
4 next
```

Stop after each line. At what point may the checker inspect a complete word? Move the body’s `1+` just before `ensures{` and repeat.

<details>
<summary>Follow the scanner</summary>

Only the semicolon finishes the definition. The first `1+` operates on a private copy of x. The second increments the ordinary argument. For x = 4 the result is 5 and the comparison leaves −1. The prompt returns `[ 5 ]`. Moving the body operation ahead of the clause produces a misplaced clause error.

Traditional Forth commonly treats the effect as a comment. Here the [signature parser](../../src/syntax/contracts.rs) records names beside typed positions. A known type on its own still works. The prompt asks for another line at end of input while a file reports an unfinished clause at the opener.

</details>

## 112 · Can a loan survive a move?

[ADV-CHECKER-018](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-018.md)

```forth
: keep ( s String -- r String ) requires{ s len } ensures{ r len } ;
"hé" string keep & len nip
"" string keep
```

Try replacing `r len` with `s len`. Can the compiler assume that the empty body always returns the input?

<details>
<summary>Trace the owner</summary>

At entry the clause reads s through a shared reference. `len` consumes the reference and yields 3 bytes, a true flag. The body moves its one owner into the result. A fresh shared loan of r yields 3 again. The last `nip` drops the owner and leaves `[ 3 ]`. An empty input fails the precondition.

The [slot checker](../../src/checker/contracts.rs) rejects a postcondition on s even here. Only entry integers survive in the specification. The body remains free to replace the owner. Use r to inspect the returned value. Reading r in a precondition would ask for a result that does not exist yet.

</details>

## 113 · Can a token hide output?

[ADV-CHECKER-019](../../arrive/systems/081-freecast-core/advances/ADV-CHECKER-019.md)

```forth
: quiet ( -- i32 ) 1 ;
: loud ( -- i32 ) 65 emit 1 ;
: choose ( -- ) requires{ 1 if ' quiet else ' loud then execute } ;
: safe ( -- ) requires{ ' quiet execute } ;
safe
```

Which definition fails before the first call? What changes if the hidden operation reads a mutable cell?

<details>
<summary>Follow both possible targets</summary>

Both arms can produce a token with effect `( -- i32 )`. The join preserves the type but loses a unique target. The [flow analysis](../../src/checker/workers.rs) follows both incoming values. The [purity check](../../src/checker/contracts.rs) finds `emit` inside loud. A literal true condition cannot exempt an arm. A mutable cell read also fails because changing the cell could change the flag.

The corrected word executes quiet, consumes the flag privately and returns no values. The check also applies to assumptions. Inspecting a constant or comparing integers is safe.

</details>

## 114 · What happens to a failed write?

[ADV-RUNTIME-011](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-011.md)

```forth
7 variable saved
: change ( x i32 -- r i32 ) requires{ x 0> } ensures{ r x = } 9 saved ! 65 emit 1+ ;
42
0 change
4 ' change execute
saved @
```

Which failure runs the body? Predict the caller stack and the visible text. Repeat with `r x 1+ =` in the guarantee.

<details>
<summary>Trace the transaction</summary>

Zero fails immediately. Four passes, writes 9, prepares A and returns 5. Comparing 5 with 4 produces zero. The [interpreter](../../src/runtime/mod.rs) reports the guarantee and `execute`, then the [session](../../src/repl/mod.rs) discards its working state. The last stack is `[ 42, 7 ]` and A never appears. With the repaired guarantee, the second call publishes A and leaves 5. Reading the cell gives `[ 42, 5, 9 ]`.

Stepping into a clause shows only its private expression. Every operation still spends the current instruction budget.

</details>

## 115 · Why save an integer before a loop?

[ADV-BACKEND-018](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-018.md)

Save this block as `walk.kf`. Compare `kforth test walk.kf --target native` with the same command for `wasi` and `wasm`.

```forth
: walk ( x i32 -- r i32 ) requires{ x 0> } ensures{ x 3 = r 0= and }
    begin 1- dup 0= until ;
test: steps T{ 3 walk -> 0 }T T{ 4 walk -> trap }T ;
```

Change the first expected value to `trap`. Does initializing the loop with 3 cause a failure?

<details>
<summary>Separate the old value from the loop variable</summary>

The loop carries 3, 2, 1, 0 through a changing stack slot. The saved x remains 3. Both comparisons succeed. With input 4, the result still reaches zero but the first comparison is false. Expect two passing assertions, then one failure after the edit.

The [Rust emitter](../../src/backend/mod.rs) lowers checked reads into locals. Release erasure happens before allocation so a skipped clause cannot leave a division, helper or loop edge behind.

</details>

## 116 · When can a Wasm export commit?

[ADV-BACKEND-019](../../arrive/systems/081-freecast-core/advances/ADV-BACKEND-019.md)

Save as `write.kf`. Run `kforth test write.kf --target wasm-direct`. Build twice with `kforth build write.kf --target wasm-direct`, adding `--contracts=trap` on the second build.

```forth
7 variable saved
export : change ( x i32 -- r i32 ) ensures{ r x <> } 9 saved ! 65 emit ;
export : read ( -- i32 ) saved @ ;
test: write T{ 3 change -> trap }T T{ read -> 7 }T ;
```

Would two passing assertions prove that calling both exports on one instance preserves 7? Change the expected trap to 3.

<details>
<summary>Distinguish a fresh test from a second call</summary>

The assertions pass in independent frames. Expecting 3 fails because the guarantee compares 3 with itself. A second, stronger experiment is needed. The [host test](../../tests/hosts.py) calls an indirect writer and a reader on the same instance. The instrumented write traps, publishes zero bytes and leaves 7. The default build returns 3, publishes A and saves 9.

The [direct wrapper](../../src/backend/direct.rs) publishes only after a successful return. It preserves a caller site in a local across nested calls.

</details>

## 117 · What makes a counterexample smaller?

[ADV-RUNTIME-012](../../arrive/systems/081-freecast-core/advances/ADV-RUNTIME-012.md)

```forth
law: small ( n i32 -- i32 ) assume{ n 0> } n 1 < ;
record: Pair ( a i32 b i32 ) ;
law: order ( p Pair -- i32 ) p Pair.a p Pair.b <= ;
```

Can zero witness the first failure? For the second, try reducing the first coordinate before touching the second. What happens when you revisit it?

<details>
<summary>Trace a reduction</summary>

The signed minimum is discarded. The maximum applies and fails. Shrinking the first law to zero would break its assumption. One is still positive and fails. The second law first fails on `[2147483647, 127]`. After reducing the right side to 0 the left can reach 1. The replay reports `[1, 0]`.

The [generator and shrinker](../../src/runtime/laws.rs) allow 256 additional candidate tuples. Every retained candidate repeats the failure class and passes the assumption for a body failure. Replacing `<=` with `=` changes the claim and needs a new run. Finite sampling cannot establish a theorem.

</details>

## 118 · When is a green run misleading?

[ADV-CORE-014](../../arrive/systems/081-freecast-core/advances/ADV-CORE-014.md)

Save as `domain.kf`. Compare `kforth test domain.kf --seed 42` with a run using `--target wasi`. Replace `0>` with `0=` and run both again.

```forth
law: domain ( n i32 -- i32 ) assume{ n 0> } n 0> ;
```

How many attempts reached the body? Why does changing the assumption fail even if the body becomes `n 0=` too?

<details>
<summary>Compute the threshold</summary>

At seed 42, 131 of 256 are discarded. All 125 applicable draws pass. With `0=` the only applicable input is zero. Leaving `0>` in the body yields a counterexample. Matching the body to `0=` gives 255 discards and one success. This is vacuous. Since 90 percent of 256 is 230.4, 230 discards meet the rule and 231 fail.

The [driver](../../src/driver/mod.rs) accepts a decimal unsigned 64-bit seed. Keep the source and generator version with it. Passing `--contracts=off` to `test` is an option error.

</details>

## 119 · Which revision owns a result?

[ADV-WEB-020](../../arrive/systems/081-freecast-core/advances/ADV-WEB-020.md)

In the playground console enter `12`. In the editor open **Examples → Contracts and laws** and press **Test**. Change `max` to `min`, test again and follow a failure link. Copy the seed and replay. Then replace the editor with this busy law and immediately stop the test.

```forth
law: busy ( n i32 -- i32 ) begin 0 until n ;
```

After stopping, enter `1 +` in the console. What should the stack contain?

<details>
<summary>Track the session and the worker separately</summary>

The example passes twice for the two assertions and once for the law. For `9 1 4` the faulty version returns 1, which is inside the range but misses the expected 4. The first link selects that assertion. The law also finds a failure of `ensures{`. Follow the second link to see the guarantee and use **Call** to find its caller. Replaying with the same text and seed repeats the reduced tuple. The busy loop consumes the guest budget unless stopped first.

The [playground](../../web/compiler.js) sends a snapshot to a [disposable worker](../../web/engine.js). Editing or stopping invalidates its reply. The original session still holds 12, so the console returns `[ 13 ]`.

</details>

## 120 · Which error should Zed show?

[ADV-TOOLING-006](../../arrive/systems/081-freecast-core/advances/ADV-TOOLING-006.md)

Open this source with the [Zed extension](../tech-direction/zed.md). Compare opening it with choosing **Run kforth tests and laws** in code actions. Replace `<>` with `=`, then try adding another `1` inside the clause.

```forth
( 🙂 ) : f ( x i32 -- r i32 ) ensures{ x r <> } ;
test: t T{ 2 f -> 2 }T ;
```

Which edit clears the failure? Which error appears without running anything?

<details>
<summary>Map positions before publishing</summary>

The original source is well typed. An explicit run compares 2 with 2 and reports the false guarantee with the call on the next line. The emoji occupies four UTF-8 bytes and two UTF-16 code units. The [language server](../../src/tooling/lsp/mod.rs) maps both spans using the checked snapshot.

The equality repair clears the result. The extra integer breaks the one-flag rule during static checking. The old action cannot run on the new revision. Reproduce the protocol with `cargo test --test lsp explicit_test_action`.

</details>

## 121 · What can five runners miss together?

[ADV-HOSTS-015](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-015.md)

Save as `edge.kf`. Predict the first failure with `kforth test edge.kf --seed 42`. Repeat on the four compiled targets. Compare with the result after replacing `<>` with `drop drop 1`.

```forth
law: edge ( n i32 -- i32 ) n -1109970394 <> ;
```

Why is testing this particular number useful when the boundary tests already cover both signed extremes?

<details>
<summary>Check the first pseudorandom draw</summary>

The first 181 draws cover fixed edges. For one integer the next value is −1109970394. That single value falsifies the law and cannot shrink. The edited law drops both integers and always passes, a much weaker specification. All runners use one generator, so agreement alone would miss a change in its order. The [host oracle](../../tests/hosts.py) independently pins the draw number, input, failure sites and counts. See the [results](../evaluations/phase-20b.md).

</details>

Try [T63 through W63](practice.jsonl) before the [worked answers](checks.md#phase-20b--contracts-and-laws).
