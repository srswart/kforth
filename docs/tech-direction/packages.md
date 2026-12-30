# Source packages · manifest format 1

A source package owns one or more knotforth library files. Try the [inspector](../../examples/inspect_package.rs) from a checkout with stable Rust. Supply all three manifests explicitly, in any order.

```sh
cargo run --locked --example inspect_package -- examples/library/base.kfp examples/library/double.kfp examples/library/triple.kfp
```

The [Double manifest](../../examples/library/double.kfp) declares a package named `scale-double`. It owns `Double` and asks [scale-base](../../examples/library/base.kfp) for `Base`. [Triple](../../examples/library/triple.kfp) requests the same module. The public word `scale` is defined in both consumer modules. Choose it with `Double::scale` or `Triple::scale` after the corresponding `use:`.

```text
format 1
package scale-double
version 1.0.0
language 0.12
public Double double.kf
requires scale-base 1.0.0 Base
```

## Declarations

A `.kfp` file is UTF-8 data. Use one declaration per line, in any order, with whitespace between fields. A `#` starts a comment through the end of the line. Blank lines are allowed. Keywords are lowercase. Unknown declarations, missing fields, extra arguments and duplicate names are errors. There is no evaluation, quoting, interpolation or directory search.

| Declaration | Meaning |
| --- | --- |
| `format 1` | Required once. Identifies this grammar. |
| `package NAME` | Required once. Start with a lowercase ASCII letter. Use lowercase ASCII letters or digits in groups separated by single hyphens. |
| `version X.Y.Z` | Required once. Three unsigned decimal 32-bit components. Only zero itself can start with zero. |
| `language 0.12` | Required once. Match this compiler's major and minor numbers. Compiler patch releases share this language version. |
| `public MODULE PATH` | At least one. Other packages can request this module. Its source still controls which words are `pub`. |
| `private MODULE PATH` | Optional, repeatable. Only files in this package may import this module. |
| `requires NAME REQUIREMENT MODULE ...` | One line per direct dependency. Give an [exact or caret requirement](#dependency-resolution-and-locking) and one or more distinct public modules. A package cannot require itself. |

A module name follows the same rules as `module:` and `use:`, including the 24-byte limit and reserved control words. Compare module names ignoring ASCII case. The local and requested names in one manifest must be distinct. Across the supplied set, each name has a single owner, including private names, because all files eventually enter the same dictionary. Any number of packages may request the same public module from its owner.

## Source boundaries

Paths use `/` relative to the manifest directory. Each component contains ASCII letters, digits, `_`, `-` or interior dots. Use a lowercase `.kf` extension. Empty components, absolute paths, drive prefixes, backslashes, leading or trailing dots, and repeated paths including case variants are errors. Each source contains exactly one [library module](prototype-contract.md#phase-12-modules-and-libraries) matching its declaration. An unlisted file supplies nothing.

The local reader accepts regular files, rejects linked manifests and symbolic links in source paths, and checks the resolved path against the package root. It assumes a stable local checkout during the read. Each manifest and each package's combined source text have separate 64 KiB limits. Other hosts retain their own input limits.

## What the inspector checks

1. [`packages::parse`](../../src/packages/manifest.rs) reads a manifest string and returns a `Manifest` or a `Diagnostic` with a byte span. It does no I/O.
2. [`packages::load`](../../src/packages/mod.rs) reads the listed manifests. It checks unique package and module owners, version requirements and public dependencies before reading the listed sources. It uses the [library scanner](../../src/syntax/modules.rs) to check headers and imports. Results follow the input order. `sources[i]` corresponds to `manifest.modules[i]`.
3. The host can pass the resulting texts to [`libraries::assemble`](../../src/libraries.rs) for import ordering and cycle checks, then `kforth::check` for types, word visibility and ownership. The inspector stops at step 2. Raw `--lib` input bypasses manifests. A successful explicit build cannot establish which package authorized an import.

Omit `base.kfp` to see a located missing dependency at `double.kfp:6:10` when Double comes first. No package is fetched. [Lesson 93](../learning/phase-19.md) runs both consumers.

## Dependency resolution and locking

Run the [lock example](../../examples/lock_packages.rs) from a checkout. Cargo's `--locked` protects the Rust dependency list. The argument after the `--` separator selects the operation on a knotforth lock. Supply a comma-separated list of direct package names, then all local candidate manifests.

```sh
cargo run --locked --example lock_packages -- locked examples/library/kforth.lock scale-double,scale-triple examples/library/base.kfp examples/library/double.kfp examples/library/triple.kfp
```

### Selection

[`packages::resolve`](../../src/packages/resolution.rs) computes an in-memory snapshot. Requests name a package, a version requirement and the public modules the requester needs. Releases always use three unsigned components. Compare components as numbers, so 1.10.0 is newer than 1.2.0.

| Requirement | Eligible versions |
| --- | --- |
| `1.2.3` | Only 1.2.3 |
| `^1.2.3` | At least 1.2.3 with major 1 |
| `^0.2.3` | At least 0.2.3 with major 0 and minor 2 |
| `^0.0.3` | Only 0.0.3 |

1. Parse up to 128 supplied manifests and require 1–128 direct root names. Duplicate root names collapse. Reject duplicate package/version pairs even when they contain identical text. All supplied manifests must parse. Only selected source files are opened.
2. Choose roots first, then unresolved dependencies. Break ties by ascending package name. For each name try versions from highest to lowest, subject to all current demands. Each package gets one version. Recompute demands when a choice changes. If a later constraint, package cycle or module ownership conflict blocks a branch, retry earlier choices. Stop at the first complete solution or after 4,096 choices. A version conflict reports the requesting paths and requirements.
3. Read and validate the selected files and check their module import order. Source errors stop the operation. They never trigger a silent fallback to an older release. Assemble the caller from the captured text via `Resolution::assemble`, then run the normal knotforth checker. This keeps word body checking separate from locking.

Each package file can import its local modules and the modules listed on its own dependency lines. A caller, including its inline modules, can import public modules of direct roots. With Double and Triple as roots, both can import Base. The caller needs to list scale-base as a third root to import it directly. This changes the lock even when the versions stay the same.

### Lock format and operations

The [example lock](../../examples/library/kforth.lock) is UTF-8 with LF endings, one final newline and a `kforth-lock 1 sha256` header. Sorted `root` lines record direct visibility. Each `package NAME VERSION DIGEST` starts a section, sorted by name. The digest covers the exact manifest bytes. A `public` or `private` line holds the module, package-relative path and source digest. A `requires` line records the target, selected version and requested modules. Module lines and dependency lines each follow declaration order. A package name and version identify its manifest independently of its local filename or checkout directory. There are no timestamps or absolute paths.

The [lock API](../../src/packages/lockfile.rs) and example use these modes.

| Operation | Effect |
| --- | --- |
| `create` | Resolve, validate, then publish a new file. Fail if it already exists. |
| `locked` | Require an existing lock. Restrict the catalog to the exact pins, reconstruct the closure and compare every byte of the lock. A missing version, changed input or extra line fails without a write. |
| `update` | Require an existing format 1 lock. Resolve afresh and explicitly accept the selected contents, including changes at unchanged versions. Review the resulting diff. |

The lock is limited to 4 MiB. Writes use a new temporary file in the same directory, sync the contents, then publish by hard link for creation or rename for replacement. The filesystem must support the chosen operation. A failed write leaves the previous lock in place. Coordinate simultaneous updates externally. The lock detects changes relative to a trusted copy, so review changes to the lock itself in version control.

See [Lesson 94](../learning/phase-19.md#94--can-the-right-answer-hide-a-stale-lock) and the [resolution tests](../../tests/resolution.rs). No registry or automatic discovery is involved.

## Portable offline bundles

A `.kfb` file carries one caller and the exact dependencies selected for its direct roots. The [Rust example](../../examples/bundle.rs) packs from a checkout using `LockMode::Locked` and refuses to overwrite a destination. See [Lesson 95](../learning/phase-19.md#95--what-travels-with-a-locked-project) for a round trip and a damaged copy.

### Format 1

Start with `kforth-bundle 1` and a single LF. Encode each regular file as a UTF-8 header, the exact payload bytes and one separator LF. A header looks like this, where `LF` means one byte `0a`.

```text
file PATH LENGTH SHA256<LF>
<exactly LENGTH bytes><LF>
```

Separate the four fields with single ASCII spaces. Use unsigned decimal byte lengths with no padding, and 64 lowercase hex digits for SHA-256 of the payload alone. Preserve UTF-8, CRLF and any final newline in the payload. Never search source text for the next header. There is no compression, timestamp, link type, directory record or end marker. End immediately after the last separator.

| Order | Logical path | Contents |
| --- | --- | --- |
| 1 | `kforth.lock` | Exact [canonical lock](#lock-format-and-operations) |
| 2 | `main.kf` | Caller, independent of its filename |
| 3 | `manifests/NAME.kfp` | One manifest per selected package in ascending ASCII package name order |
| 4 | `sources/NAME/PATH` | Every declared file, including private modules, grouped in that same package order and then in declaration order |

Use the manifest's normalized relative path for `PATH`. A shared dependency appears once. Unselected releases and unrelated files stay behind. The encoded limit is 8 MiB including framing, with at most 4,096 files, 512 ASCII bytes per logical path and 608 bytes per header excluding LF. The lock is limited to 4 MiB. Allow up to 64 KiB each for the caller, each manifest and each package's combined sources. The resolver's root, package and search limits still apply.

### Opening a project

1. [`bundle::export`](../../src/packages/bundle.rs) takes a `Resolution` and caller. It checks assembly and uses only the captured texts. It never rescans the directory.
2. `bundle::import(bytes, expected_lock)` compares the first file with a separately supplied lock. The lock names the roots and exact pins. For each expected manifest, check the entry name, length, checksum, UTF-8, manifest syntax and pinned identity. Pass the resulting inputs back through the resolver.
3. Read each expected module in order. Only the next exact logical name is valid. Reject duplicate, linked, escaping, missing, reordered or trailing entries. Check ownership and imports, reconstruct the canonical lock from the received texts and compare every byte again. A changed source with a newly computed entry checksum still fails this comparison.
4. Check caller assembly and direct visibility before returning an owned `Project`. Only then can a host replace its previous project. `Project::assemble()` prepares the input for the usual checker or interpreter. Import itself performs no filesystem access, extraction, network lookup, installation or execution.

**Trust comes from outside the bundle.** Supply a lock from a reviewed revision or another trusted channel. Anyone able to replace the contents can recompute every internal checksum. The dependency lock excludes `main.kf` so that different callers can share it. Review the caller or verify an independently authenticated digest of the entire bundle before execution. Successful inspection alone makes no claim about the publisher, type correctness or runtime behavior.

The [bundle tests](../../tests/bundles.rs) exercise this API. The CLI and [offline playground](repl-contract.md#locked-browser-projects) both open these files. The playground applies a further 64 KiB combined source limit and checks the caller as a program before replacing the editor files.

## Locked projects in the CLI

Use `kforth check --project DIR`, `kforth build --project DIR [--target TARGET]` or `kforth repl --project DIR`. A [local project](../../examples/library/kforth.project) groups a caller, direct packages and candidate manifests. The compiler never searches parent directories. Existing file commands and `--lib` or `--stdlib` attachments remain available. A project or bundle selection takes the place of the file and all attachments. Combining them is a usage error before any files are opened.

### Project file

`DIR/kforth.project` is a trusted local UTF-8 file up to 64 KiB. Place one field and one value per line separated by a single space. Blank lines and whole lines beginning with `#` are ignored. Values can contain interior spaces. Use `format 1` and one `caller PATH`. Each `root NAME` authorizes the public modules of a direct package. Each `manifest PATH` supplies one candidate to the resolver. The file permits up to 128 distinct roots and 128 distinct paths. A dependency-free starter uses a header-only lock. A nonempty catalog requires at least one root. Unknown fields and duplicate declarations are errors.

**Resolve recorded paths from DIR.** This includes the caller and manifest arguments to `init` and `add`. They must be relative. A local project may name shared packages via `../`. Review a project file before opening it. The more restrictive [package source paths](#source-boundaries) still resolve inside each manifest's own directory. A portable bundle never uses these local project paths.

| Command after `kforth project` | Effect |
| --- | --- |
| `init [DIR]` | Create a starter in DIR (default `.`) with `main.kf`, an assertion and an empty dependency lock. Reuse an existing caller without replacing it. |
| `init DIR CALLER` | Create a project around an existing caller. Create the directory if needed. Refuse an existing project file. |
| `add DIR FILE...` | Validate the manifests and append their relative paths and any new direct root names in one edit. |
| `add DIR --dependency FILE...` | Add candidates without granting the caller direct visibility. |
| `lock DIR` | Resolve the roots and create `DIR/kforth.lock` once. |
| `inspect DIR` | Verify and print the canonical dependency lock. Use `check` to check the caller too. |
| `update DIR` | Resolve afresh and replace the existing lock on success. Review the diff. |
| `bundle DIR OUT.kfb` | Verify the lock, assemble the caller and export a new file at the specified output path. |
| `inspect --bundle FILE --lock TRUSTED` | Verify the portable project and print the dependency lock without running the caller. |

The project file and lock are separate. Adding a newer release preserves the current pin. Adding a new root requires an explicit update of an existing lock. Coordinate edits to the same project externally. The [loader](../../src/packages/project.rs) limits the caller to 64 KiB. The [terminal](repl-contract.md#locked-terminal-projects) also applies its 64 KiB limit to the combined input.

### Using a verified snapshot

Substitute `--bundle FILE --lock TRUSTED` for `--project DIR` on check, build or repl to reopen a bundle with an independent lock. Both selectors require the exact locked graph and preserve the [caller trust boundary](#opening-a-project). File arguments for the bundle, external lock and output follow the shell's working directory. The CLI never runs an install script.

The [driver](../../src/driver/project.rs) verifies the sources before checking the program or opening a build output. Builds use the selected directory or bundle path as the build key. Failed builds exit unsuccessfully and print no path. An artifact from an earlier successful build may still exist. Always check the exit status. A running terminal keeps its snapshot until you explicitly reload it.

See [Lesson 96](../learning/phase-19.md#96--which-project-changed) and the [command tests](../../tests/projects.rs).
