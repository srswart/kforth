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

Cargo's `--locked` protects Rust dependencies. The operation after `--` controls the knotforth lock.

</details>

**Force a conflict.** In `lock-lab/triple.kfp` change only `requires scale-base 1.0.0 Base` to `requires scale-base 2.0.0 Base`. Save a copy of the current lock elsewhere, repeat the update command and compare the two files. Which two paths explain the failure?

<details>
<summary>Diagnose and repair</summary>

`scale-double → scale-base` asks for 1.0.0. `scale-triple → scale-base` asks for 2.0.0. Adding another version of Base alone cannot satisfy those exact demands simultaneously. Both consumers must agree on one compatible provider. Restore Triple's original requirement and retry the locked check. The failed update left the previous lock intact.

Run `cargo test --locked --test resolution`. In the [update test](../../tests/resolution.rs) both consumers accept `^1.0.0`. Adding 1.10.0 leaves an existing 1.2.0 pin alone. An explicit update prefers 1.10.0 because version components compare numerically. Try [T52 through W52](practice.jsonl) before reading the [answers](checks.md#package-locks).

</details>

## 95 · What travels with a locked project?

**Predict before running.** You have an empty directory, a built inspector, a trusted copy of `kforth.lock` and one bundle. Both Double and Triple need Base. How many copies of `base.kf` must travel? Does carrying Base let the caller import it?

<details>
<summary>Count the files</summary>

Eight entries travel. The lock and caller come first, then three manifests and three module files. The resolver selects one shared Base. Only Double and Triple are direct roots. The caller can use their public modules. Trying `use: Base` in the caller fails even though its bytes are present.

</details>

### Try it offline

Start at the checkout root with stable Rust, Cargo and Python 3. These shell commands build the example once and use a fresh directory. On Windows the built example has an `.exe` suffix.

```sh
cargo build --locked --example bundle
lab=$(mktemp -d)
cp target/debug/examples/bundle "$lab/"
cp examples/library/kforth.lock "$lab/"
"$lab/bundle" pack examples/library/kforth.lock examples/library/combined.kf "$lab/combined.kfb" scale-double,scale-triple examples/library/base.kfp examples/library/double.kfp examples/library/triple.kfp
(cd "$lab" && ./bundle inspect kforth.lock combined.kfb)
```

The inspector prints three lines, `scale-base 1.0.0`, `scale-double 1.0.0` and `scale-triple 1.0.0`. It needs no checkout or cache. Supply your own trusted lock, here copied from the checkout before packing.

The reader verifies exact bytes, package ownership and visible imports. It never executes a word. A host can hand the assembled source to knotforth for stack, type and ownership checks before execution. Unlike a Forth session that loads a file into the current dictionary as it reads, this reader builds a separate project first.

### Trace the caller

[Combined](../../examples/library/combined.kf) runs `4 combined`. Predict the stack after each word. What would [Difference](../../examples/library/difference.kf) return using the same lock?

<details>
<summary>Walk the stack, with the top on the right</summary>

| Token | Stack | What changed |
| --- | --- | --- |
| `4` | `[ 4 ]` | Input |
| `dup` | `[ 4 4 ]` | Two copies of the integer |
| `Double::scale` | `[ 4 8 ]` | Base multiplies by two |
| `swap` | `[ 8 4 ]` | The original input is on top |
| `Triple::scale` | `[ 8 12 ]` | Base multiplies by three |
| `+` | `[ 20 ]` | Add the results |

Difference arranges the values for `12 8 -`, leaving `[ 4 ]`. Both callers use exactly the same libraries. Run `cargo test --locked --test bundles portable_in_both_orders` to execute both after their source directories disappear.

</details>

### Break a copy

This edit preserves every entry length. Predict which check fails. Does replacing just the entry checksum fix it?

```sh
python3 - "$lab" <<'PY'
from pathlib import Path
import sys
lab = Path(sys.argv[1])
data = (lab / "combined.kfb").read_bytes()
assert data.count(b"Factor.n *") == 1
(lab / "changed.kfb").write_bytes(data.replace(b"Factor.n *", b"Factor.n +"))
PY
(cd "$lab" && ./bundle inspect kforth.lock changed.kfb)
(cd "$lab" && ./bundle inspect kforth.lock combined.kfb)
cargo test --locked --test bundles expected_lock_protects_dependencies
```

<details>
<summary>Diagnose the failure and decide what to trust</summary>

The first inspection fails with `checksum mismatch for sources/scale-base/base.kf`. The second succeeds. Recomputing the entry checksum alone gets past the file check. Rebuilding the lock from these bytes exposes the change to Base. Restore the original source to keep the approved dependency.

If you accept the sender's altered lock as well, the two calls become `4 2 +` and `4 3 +`. The total is now 13. The test demonstrates both outcomes.

One more trap remains. Changing the caller to `5 combined` and refreshing its checksum passes the original dependency lock. It returns 25. Review the caller or verify the whole bundle against a trusted digest before running it.

</details>

Read the [format](../tech-direction/packages.md#portable-offline-bundles) and [reader](../../src/packages/bundle.rs). Try [T53 through W53](practice.jsonl) before opening the [answer key](checks.md#offline-bundles).

## 96 · Which project changed?

**Predict before running.** Two projects share Double, Triple and Base. A new Double uses a factor of five. You add it to both projects and update only the first. Does either running program change immediately? What will the next two terminals compute?

### Build two projects

Use a POSIX shell from the checkout root. Start with `cargo build --locked` and use the executable below. If you have installed this version of knotforth, start from the extracted kit and replace the first line below with `kf=kforth`.

```sh
kf="$PWD/target/debug/kforth"
lab=$(mktemp -d)
cp -R examples/library "$lab/shared"
printf 'Lab directory %s\n' "$lab"
cd "$lab"
"$kf" project init a ../shared/combined.kf
"$kf" project init b ../shared/difference.kf
for app in a b
do
  "$kf" project add "$app" ../shared/double.kfp ../shared/triple.kfp
  "$kf" project add "$app" --dependency ../shared/base.kfp
  "$kf" project lock "$app"
  "$kf" check --project "$app"
  printf '.s\nmain\n' | "$kf" repl --project "$app"
done
```

<details>
<summary>Trace the original two stacks</summary>

Each new session starts at `[ ]`. It loads the caller’s definitions and imports. You decide when to call `main`.

| Step | Combined in a | Difference in b |
| --- | --- | --- |
| `4 dup` | `[ 4 4 ]` | `[ 4 4 ]` |
| First scale | `[ 4 8 ]` | `[ 4 12 ]` |
| `swap` | `[ 8 4 ]` | `[ 12 4 ]` |
| Second scale | `[ 8 12 ]` | `[ 12 8 ]` |
| `+` or `-` | `[ 20 ]` | `[ 4 ]` |

The driver resolves and verifies the files first. The checker sees the same modules and stack effects as before. At runtime a call uses the definition in the loaded dictionary. Like an ordinary Forth session, it keeps that definition until you change the session.

</details>

### Offer a new version

Stay in the same shell. The version and the factor change in copies of two files. The name Double stays the same.

```sh
mkdir newer
sed 's/version 1.0.0/version 1.1.0/' shared/double.kfp > newer/double.kfp
sed 's/2 Base::Factor/5 Base::Factor/' shared/double.kf > newer/double.kf
"$kf" project add a ../newer/double.kfp
"$kf" project add b ../newer/double.kfp
"$kf" project inspect a | grep '^package scale-double '
"$kf" project update a
for app in a b
do
  "$kf" project inspect "$app" | grep '^package scale-double '
  printf 'main\n' | "$kf" repl --project "$app"
done
```

<details>
<summary>Compare the version, the lock and the answer</summary>

Adding a candidate leaves both locks at 1.0.0. Updating a selects 1.1.0. Its new session computes `4 × 5 + 4 × 3 = 32`. Project b still uses 1.0.0 and returns `12 − 8 = 4`. Updating b too would give `12 − 20 = −8`. An already open terminal keeps its original definitions until a successful `.reload`.

The projects can even point at the same caller. The compiler uses the project directory to separate their build outputs. Run `cargo test --locked --test projects` from the checkout to see that case.

</details>

### Make a reload fail

Open `"$kf" repl --project b`. Enter `7`. In a second shell, change to the lab directory printed earlier. Keep the original and append a blank line to your lab copy.

```sh
cp shared/base.kf saved.kf
printf '\n' >> shared/base.kf
```

In the open knotforth terminal, try the following lines.

```forth
.reload
.s
4 difference
use: Base
.s
```

<details>
<summary>Diagnose the two errors independently</summary>

The reload sees a stale dependency lock and keeps the previous project. The first `.s` still shows `[ 7 ]`. The earlier definition of `difference` gives `[ 7, 4 ]`. Importing Base directly fails because `--dependency` supplied it only to the two roots. The final stack stays `[ 7, 4 ]`.

Run `cp saved.kf shared/base.kf` in the second shell and enter `.reload` in knotforth. Success replaces the dictionary and clears the stack. Only use `project update` if you intend to accept new dependency bytes. For a scripted reproduction, run `cargo test --locked --test projects a_stale_lock`.

</details>

Try [T54 through W54](practice.jsonl), then compare with the [answer key](checks.md#locked-terminal-projects). The [CLI reference](../tech-direction/packages.md#locked-projects-in-the-cli) also explains how to reopen a portable bundle.

## 97 · What survives a failed open?

**Predict before running.** You have a compiled project and an execution token on the stack. You try to open another project with a damaged Base. Which files will the editor show? Will the token still call the original word? Can you still download the previous build?

### Keep a reference to the old word

Open `kforth.html` from the current binary kit, or run `python3 web/build.py` and open `target/kforth.html`. This works offline once the page is built. Select **Libraries → Combined → Done**. Read the caller, press **Run**, then enter this line in the console.

```forth
4 ' Double::scale
```

Press **Compile**. Call `combined` with argument `4` in the build panel. Predict the stack after the compiled call.

<details>
<summary>Trace the two calculations</summary>

| Step | Live stack | Compiled call |
| --- | --- | --- |
| Run Combined | `[ 20 ]` | No build yet |
| Push `4` | `[ 20, 4 ]` | Unchanged |
| Quote `Double::scale` | `[ 20, 4, token ]` | Unchanged |
| Compile and call `combined(4)` | `[ 20, 4, token ]` | Returns 20 |

The caller adds `4 × 2` to `4 × 3`. The quoted word on the stack represents only the first scale operation. Like a Forth execution token, it defers the call until `execute`. Here the token also carries the checked effect `( i32 -- i32 )`. The generated module runs separately from that dictionary.

</details>

### Damage one byte

Open **Libraries** and choose **Save bundle** and **Save lock**. For this exercise both files come from a known built-in sample. In the download directory, run this Python 3 command. Use fresh filenames so you keep the original.

```sh
python3 - <<'PY'
from pathlib import Path
data = Path("project.kfb").read_bytes()
assert data.count(b"Factor.n *") == 1
Path("damaged.kfb").write_bytes(data.replace(b"Factor.n *", b"Factor.n +"))
PY
```

Choose `damaged.kfb` and `kforth.lock` under **Locked project**, then press **Verify and open**. Close the dialog with **Done**. Look for the previous Wasm download and enter `execute` in the console.

<details>
<summary>Check the failure and the old token</summary>

The error identifies the checksum mismatch in `sources/scale-base/base.kf`. The editor still holds Combined, and the previous compiled download is available. The original token consumes 4 and leaves `[ 20, 8 ]`. Replacing only some files could have redirected a saved token or changed the meaning of later calls. The reader stages the entire project first.

On a phone you can exercise the same rollback without Python. Choose the downloaded bundle in both pickers if your file manager permits it. The expected lock header check fails earlier, with the same state preserved.

</details>

### Move the project back to the terminal

Select **Libraries → Difference → Done**. Try `.s` before pressing **Run**. Then run Difference, change `4 difference` to `5 difference` and run again. In **Libraries** choose **Save bundle**. Use the new filename and your original example lock with the installed CLI.

```sh
kforth project inspect --bundle project.kfb --lock kforth.lock
kforth repl --bundle project.kfb --lock kforth.lock
```

Enter `main`. What if you edit `base.kf` instead of the caller?

<details>
<summary>Explain what changed</summary>

Opening Difference invalidates the old build but leaves `[ 20, 8 ]` in the console. Run replaces that stack with `[ 4 ]` because `12 8 -` gives 4. With input 5 the result is `15 10 -`, or 5. The terminal starts empty and `main` produces `[ 5 ]`. The original lock still works because both callers use the same locked sources.

An edit to Base invalidates the downloaded build option and blocks Run, Compile and Save bundle. Choose **Restore libraries** to recover the original dependency bytes while keeping the caller edit. For a deliberate library change, review and update the local project and reopen the new bundle with its trusted lock.

</details>

The [offline checks](../../tests/browser_bundles.py) compare files and execute the downloaded modules with the network disabled. Try [T55 through W55](practice.jsonl) before reading the [answers](checks.md#offline-playground-projects).
