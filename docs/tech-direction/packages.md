# Source packages · manifest format 1

A source package owns one or more kforth library files. Try the [inspector](../../examples/inspect_package.rs) from a checkout with stable Rust. Supply all three manifests explicitly, in any order.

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
| `requires NAME X.Y.Z MODULE ...` | One line per direct dependency. Give its exact version and one or more distinct public modules. A package cannot require itself. |

A module name follows the same rules as `module:` and `use:`, including the 24-byte limit and reserved control words. Compare module names ignoring ASCII case. The local and requested names in one manifest must be distinct. Across the supplied set, each name has a single owner, including private names, because all files eventually enter the same dictionary. Any number of packages may request the same public module from its owner.

## Source boundaries

Paths use `/` relative to the manifest directory. Each component contains ASCII letters, digits, `_`, `-` or interior dots. Use a lowercase `.kf` extension. Empty components, absolute paths, drive prefixes, backslashes, leading or trailing dots, and repeated paths including case variants are errors. Each source contains exactly one [library module](prototype-contract.md#phase-12-modules-and-libraries) matching its declaration. An unlisted file supplies nothing.

The local reader accepts regular files, rejects linked manifests and symbolic links in source paths, and checks the resolved path against the package root. It assumes a stable local checkout during the read. Each manifest and each package's combined source text have separate 64 KiB limits. Other hosts retain their own input limits.

## What the inspector checks

1. [`packages::parse`](../../src/packages/manifest.rs) reads a manifest string and returns a `Manifest` or a `Diagnostic` with a byte span. It does no I/O.
2. [`packages::load`](../../src/packages/mod.rs) reads the listed manifests. It checks unique package and module owners, exact versions and public dependencies before reading the listed sources. It uses the [library scanner](../../src/syntax/modules.rs) to check headers and imports. Results follow the input order. `sources[i]` corresponds to `manifest.modules[i]`.
3. The host can pass the resulting texts to [`libraries::assemble`](../../src/libraries.rs) for import ordering and cycle checks, then `kforth::check` for types, word visibility and ownership. The inspector stops at step 2. Raw `--lib` input bypasses manifests. A successful explicit build cannot establish which package authorized an import.

Omit `base.kfp` to see a located missing dependency at `double.kfp:6:10` when Double comes first. No package is fetched. [Lesson 93](../learning/phase-19.md) runs both consumers. [ADV-PACKAGES-002](../../arrive/systems/081-freecast-core/advances/ADV-PACKAGES-002.md) will address version selection, graph checks and locking.
