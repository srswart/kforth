# Extending compile-time programming in knotforth

**Implemented in knotforth v0.8.0.** Phase 10 delivers the four steps originally proposed here. All examples below run in a fresh REPL. Open **Examples → Compile-time code** to try the combined program. See [lessons 37–40](../learning/phase-10.md) for exercises and the [language contract](prototype-contract.md#phase-10-compile-time-programming) for limits.

## What a Rust macro and a defining word have in common

Both let the author write one recipe that produces code. Rust's `macro_rules!` matches token patterns and emits syntax. A knotforth defining word specializes a checked sequence of instructions. The expression in brackets plays the role of a Rust constant expression. It computes a value for that recipe.

Try these three submissions in either REPL.

```forth
define: adder ( i32 -- i32 ) param + ;
[ 6 7 * ] make adder add-42
1 add-42
```

1. The checker validates the body as if `param` pushed an integer. The input listed before `--` belongs to future callers.
2. At definition time, an isolated stack goes from `[]` to `[6, 7]` to `[42]`. The checker copies the instructions and replaces every `param` with the literal 42. Think of the result as `: add-42 ( i32 -- i32 ) 42 + ;`.
3. At run time, the caller's stack goes from `[1]` to `[1, 42]` to `[43]`. The multiplication has already happened. The browser can do this in its Wasm interpreter without invoking Rust's compiler.

Traditional Forth `CREATE ... DOES>` can give a new word storage and run-time behavior. Here the new word gets an immutable capture. An execution token such as `' add-42` selects an existing function at run time. It grants no access to the compiler.

## Four ways to use the compiler

### 1. Reuse the evaluator for computed constants

```forth
[ 6 7 * ] constant answer
: main ( -- i32 ) answer ;
```

Submit `answer` to get 42. The parser attaches the bracketed expression to the constant declaration. The checker evaluates it in source order and installs an ordinary integer constant. A forward reference, extra result or division by zero points to the failure and identifies the proposed name. Existing literal constants work unchanged. Variables and buffers still require literal sizes or initial values.

### 2. Give templates named, typed captures

```forth
define: affine captures( scale i32 offset i32 ) ( i32 -- i32 )
    param scale * param offset + ;
[ 2 3 ] make affine twice-plus-three
4 twice-plus-three
```

The first capture binds the lower cell 2 and the last binds the top cell 3. The result is 11. Capture names are local to the template and ignore ASCII case. The checker resolves each use to a slot, rejects duplicate and unused slots and checks the exact result list before substitution. The original unnamed `param` shorthand remains available. Value captures accept only copyable integers. A loan must never outlive its source.

### 3. Pass checked code to a template

```forth
define: twice captures( step code( i32 -- i32 ) ) ( i32 -- i32 )
    splice step splice step ;
[ { 1+ } ] make twice plus-two
40 plus-two
```

A quotation is a sequence of checked instructions with an explicit stack effect. Its body runs when the generated word runs. Here each splice calls the same private helper with a new frame. The two calls produce 41 and 42. Branches, loops and saved return-stack values stay local. A quotation can consume and return an owned value, but cannot close over a live REPL value or leave a reference on its result stack.

Write braces as separate tokens at the top level of the brackets. For mixed captures, each consecutive group of integers has an independent staged stack. Code positions consume exactly one quotation. Try this example in a fresh session.

```forth
define: pipeline captures( a i32 f code( i32 -- i32 ) b i32 )
    ( -- i32 ) param a splice f param b + ;
[ 1 2 + { 2* } 4 ] make pipeline ten
ten
```

The first group computes 3, the braces supply a doubling operation and the last group computes 4. The runtime result is 10. Template names resolve at definition time. A fragment sees definitions preceding its `make`. Each fragment must satisfy the declared effect even when its branch is skipped. `see ten` records the template and invocation sites, integer values and quotation location.

### 4. Emit instructions with compiler words

A common Forth pattern uses `IMMEDIATE` and `POSTPONE` to extend compilation. In knotforth, `compiler:` marks a word as compiler-only when it is defined. The use case is inserting a short operation sequence in an existing definition without adding another runtime call frame. You can share that sequence between definitions and quotations.

```forth
: inc ( i32 -- i32 ) 1+ ;
compiler: finish! ( i32 -- i32 )
    postpone dup postpone *
    literal 5 postpone +
    postpone ' inc postpone execute ;
: score ( i32 -- i32 ) finish! ;
6 score
```

At definition time the checker resolves the operations and verifies the declared effect. In `score` it rechecks the sequence against the caller's value IDs and active loans. At runtime 6 becomes 36, then 41, then 42.

| Recipe action | What it inserts |
|---|---|
| `literal 5` | An instruction to push the signed integer 5 |
| `postpone dup` | A checked primitive operation |
| `postpone inc` | A call to an earlier word |
| `postpone ' inc` | A typed execution token for an earlier user word |
| `postpone finish!` | The checked instructions of an earlier compiler word |

Recipes accept straight-line actions. Put conditional logic and loops in an ordinary helper and postpone its call. Ordinary words, templates and brace-delimited quotations can use recipes. The prompt and staged expressions cannot invoke a compiler word directly. An earlier word containing expanded operations may run during staging only if all operations pass the purity check.

The compiler provides no raw memory access, token-stream rewriting, arbitrary Rust calls or general `IMMEDIATE` toggle. The action names `literal` and `postpone` have special meaning only inside a compiler recipe. The exclamation mark is a naming choice.

## Rules for every step

- Inspect every branch, transitive call and quoted target that could **run during compilation**. Pure integer operations are the starting allowlist. A runtime Rust binding, even a deterministic checksum, earns no automatic permission. Distinguish emitting a runtime call from executing it now.
- Staged computation shares 4,096 executed instructions and a 64-call depth limit. The 256 generated entries include private quotation helpers. Their checked bodies, specializations and inline recipe expansions share a 16,384-instruction allowance. Recipe chains have at most 32 levels. Source order prevents recursive expansion.
- Publish only after every check succeeds. A failed interactive submission must leave the previous dictionary, stack, output, storage, cached values and budget intact. Reuse cached captures only for an unchanged source prefix and identical dependencies. Invalidate on reset or replacement. Never persist a raw dictionary index across dictionaries.
- Compare the [portable example](../../examples/metaprogramming.kf) across native, WASI, browser Wasm and both REPLs. Run `cargo test --frozen --test metaprogramming` to inspect the generated operations, error cases and rollback behavior.

## Questions for implementers

1. Which stack supplies 1 and which stack supplies 42 in the working example?
2. What would the affine example yield if the implementation popped captures in declaration order? Which input would hide that bug?
3. Why is copying a recipe different from copying a `String` on its data stack?
4. If a false branch calls a host wrapper during staging, where should the diagnostic originate?

Follow the [current contract](prototype-contract.md#phase-8-compile-time-expressions), [specializer](../../src/checker/dictionary.rs), [stage checker](../../src/checker/stage.rs) and [Phase 8 exercises](../learning/phase-8.md).
