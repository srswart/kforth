# Phase 19 · Source packages

## 93 · Who owns Base?

**Predict before running.** [Double](../../examples/library/double.kf) needs `Base::Factor` and `Base::apply`. If the file `base.kf` is right beside `double.kf`, will inspecting Double alone work? What changes if you supply both manifests?

From a checkout, try these two commands.

```sh
cargo run --quiet --locked --example inspect_package -- examples/library/double.kfp
cargo run --quiet --locked --example inspect_package -- examples/library/double.kfp examples/library/base.kfp
```

<details>
<summary>Follow the lookup</summary>

The first command stops at `double.kfp:6:10` on `scale-base`. The inspector reads only the manifests you name. The second command reports both versions, files and public modules. Follow three names in order.

| Name | Where it appears | What the checker learns |
| --- | --- | --- |
| `scale-base` | `requires scale-base 1.0.0 Base` | Which package and version must provide the module |
| `Base` | `public Base base.kf` and `module: Base` | Which file owns the module and who may request it |
| `Factor` | `pub record: Factor` | Which record Double may construct after `use: Base` |

The [manifest parser](../../src/packages/manifest.rs) reads data. The [loader](../../src/packages/mod.rs) checks the named providers and source imports. The language checker later checks the record and word bodies. At run time no package search takes place.

</details>

**Trace the stack.** Start the REPL from the checkout with the same sources and one more library, Triple. Supply the `.kf` files explicitly.

```sh
cargo run --quiet --locked -- repl --lib examples/library/triple.kf --lib examples/library/double.kf --lib examples/library/base.kf
```

```forth
use: Double
use: Triple
99 4 dup Double::scale swap Triple::scale +
clear
99 4 dup scale swap Triple::scale +
.s
```

<details>
<summary>Trace the values and the failed lookup</summary>

| After | Stack, top on right |
| --- | --- |
| `99 4 dup` | `99 4 4` |
| `Double::scale` | `99 4 8` |
| `swap` | `99 8 4` |
| `Triple::scale` | `99 8 12` |
| `+` | `99 20` |

Inside Double, the private `factor` word constructs a `Base::Factor` holding 2. `Base::apply` reads the field and multiplies it by 4. Triple supplies 3 instead. The modules share Base.

Traditional Forth search order can choose the first matching word. Here both imported modules publish `scale`. The checker asks you to qualify the call. After `clear`, the bad line fails before pushing 99, so `.s` gives `[ ]`.

</details>

**Repair an ownership mistake.** Work in a copy of `examples/library`. Change only the last word of the [Double manifest](../../examples/library/double.kfp) from `Base` to `Factor`. Predict which command fails. The following commands assume your copy is named `library-copy` in the checkout.

```sh
cargo run --quiet --locked --example inspect_package -- library-copy/double.kfp library-copy/base.kfp
cargo run --quiet --locked -- repl --lib library-copy/double.kf --lib library-copy/base.kf
```

Enter `use: Double 4 Double::scale`. Explain the difference and fix the manifest without editing any Forth.

<details>
<summary>Repair and evidence</summary>

The inspector points to `Factor` at line 6, column 27. Factor is a public record inside Base. The package exports the module `Base`. Restore `requires scale-base 1.0.0 Base`. A lower-case `base` works too. The REPL returns `[ 8 ]` even before the repair because `--lib` supplies raw source files directly. The arithmetic alone cannot verify the package declaration.

Run `cargo test --locked --test packages`. The tests compare package sources with the explicit assembly, then run [combined](../../examples/library/combined.kf) and [difference](../../examples/library/difference.kf) to get 20 and 4. Try [T51 through W51](practice.jsonl) before opening the [answers](checks.md#source-packages).

</details>

## 94 · Can the right answer hide a stale lock?

**Predict.** Double and Triple both request Base 1.0.0. The caller imports Double and Triple. How many copies of Base does it need? May the caller also write `use: Base`? What happens if you reverse the order of the three files?

Check the [published lock](../../examples/library/kforth.lock) from the repository root. This command only reads it.

```sh
cargo run --quiet --locked --example lock_packages -- locked examples/library/kforth.lock scale-triple,scale-double examples/library/triple.kfp examples/library/double.kfp examples/library/base.kfp
```

<details>
<summary>Trace the diamond</summary>

Both roots point to one package. Find two `requires scale-base 1.0.0 Base` lines and one `package scale-base` line. The [resolver](../../src/packages/resolution.rs) makes the same selection in either order. The caller can import Base only if scale-base is also a direct root. Adding that root changes the lock.

| During resolution or execution | Result |
| --- | --- |
| Inspect Double and Triple | Both request one public module, Base |
| Intersect their version demands | One choice, scale-base 1.0.0 |
| Assemble [combined](../../examples/library/combined.kf) | One shared definition of `Base::apply` |
| `4 dup Double::scale` | `4 8` |
| `swap Triple::scale +` | `20` |

The graph decides whose code is available before the first integer reaches the data stack. The original Forth words run unchanged.

</details>

**Try a harmless edit.** Copy `examples/library` into a new `lock-lab` directory at the checkout root. Leave the originals alone. In the copy append a blank line to `base.kf`. Predict the result of each command.

```sh
cargo run --quiet --locked --example lock_packages -- locked lock-lab/kforth.lock scale-double,scale-triple lock-lab/base.kfp lock-lab/double.kfp lock-lab/triple.kfp
cargo run --quiet --locked -- repl --lib lock-lab/base.kf --lib lock-lab/double.kf --lib lock-lab/triple.kf
```

Enter `use: Double use: Triple 4 dup Double::scale swap Triple::scale +` in the REPL.

<details>
<summary>Compare the two checks</summary>

The locked check reports a stale source for scale-base. Adding a blank line changes the SHA-256 digest of the raw bytes. The explicit REPL still returns `[ 20 ]`. Restore the original file to keep the old lock. To accept the change deliberately in your copy, run these commands and compare the lock with the original. Only the digest on the `public Base` line should differ.

```sh
cargo run --quiet --locked --example lock_packages -- update lock-lab/kforth.lock scale-double,scale-triple lock-lab/base.kfp lock-lab/double.kfp lock-lab/triple.kfp
cargo run --quiet --locked --example lock_packages -- locked lock-lab/kforth.lock scale-double,scale-triple lock-lab/base.kfp lock-lab/double.kfp lock-lab/triple.kfp
```

Cargo's `--locked` protects Rust dependencies. The operation after `--` controls the kforth lock.

</details>

**Force a conflict.** In `lock-lab/triple.kfp` change only `requires scale-base 1.0.0 Base` to `requires scale-base 2.0.0 Base`. Save a copy of the current lock elsewhere, repeat the update command and compare the two files. Which two paths explain the failure?

<details>
<summary>Diagnose and repair</summary>

`scale-double → scale-base` asks for 1.0.0. `scale-triple → scale-base` asks for 2.0.0. Adding another version of Base alone cannot satisfy those exact demands simultaneously. Both consumers must agree on one compatible provider. Restore Triple's original requirement and retry the locked check. The failed update left the previous lock intact.

Run `cargo test --locked --test resolution`. In the [update test](../../tests/resolution.rs) both consumers accept `^1.0.0`. Adding 1.10.0 leaves an existing 1.2.0 pin alone. An explicit update prefers 1.10.0 because version components compare numerically. Try [T52 through W52](practice.jsonl) before reading the [answers](checks.md#package-locks).

</details>
