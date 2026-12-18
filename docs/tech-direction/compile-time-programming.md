# Extending compile-time programming in kforth

**Design proposal.** Only the first example runs today. The later examples sketch possible syntax. This work can proceed independently of Rust crate integration.

## What a Rust macro and a defining word have in common

Both let the author write one recipe that produces code. Rust's `macro_rules!` matches token patterns and emits syntax. A kforth defining word specializes a checked sequence of instructions. The expression in brackets plays the role of a Rust constant expression. It computes a value for that recipe.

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

## Proposed steps, smallest first

### 1. Reuse the evaluator for computed constants

```forth
[ 6 7 * ] constant answer
: main ( -- i32 ) answer ;
```

Teach the parser to attach a staged expression to a constant declaration. Check it at that point in source order. Reuse the existing evaluator and install a normal integer constant. Keep ordinary literal declarations compatible. A forward reference, extra result or division by zero must point at the expression and identify the proposed name. Start here because it tests the separation between computing a value and installing a definition.

### 2. Give templates named, typed captures

```forth
define: affine captures( scale i32 offset i32 ) ( i32 -- i32 )
    param scale * param offset + ;
[ 2 3 ] make affine twice-plus-three
4 twice-plus-three
```

The first capture binds the lower cell 2 and the last binds the top cell 3. The result is 11. Resolve each capture to a slot at template checking time. Verify the exact result list before substitution. Reject duplicate names and mismatched arity. Initially accept only copyable integers. Keep the single unnamed `param` shorthand. Capturing an owner would need an explicit policy for destruction and repeated calls. A loan must never outlive its source.

### 3. Pass checked code to a template

```forth
define: twice captures( step code( i32 -- i32 ) ) ( i32 -- i32 )
    splice step splice step ;
[ { 1+ } ] make twice plus-two
40 plus-two
```

A quotation would hold checked code with its input and output types. Its body runs when the generated word runs. First implement each splice as a call to a private checked helper. This keeps branches, loops and return-stack indices local. Allow duplication of the recipe only when each application independently type-checks. Reject a shared read where the helper expects an exclusive loan. Reject a quotation that closes over a live REPL value.

Resolve names in the source scope where each fragment was written. Use dictionary identities for calls and fresh value identities for new instructions. Run the usual type, ownership, join and return-stack checks over the result before publishing it. Keep the template, quotation and `make` locations for diagnostics. Test two instantiations with different helpers and a conflicting caller name.

### 4. Consider restricted compiler words

Forth's `IMMEDIATE` and `POSTPONE` suggest a way to extend compilation itself. Expose a small builder that can emit a typed literal, a resolved call or a checked quotation. Give it a separate compiler-only effect. Keep the parser, host functions, crate registry and raw memory private. Require a concrete use case that the first three steps cannot express before introducing a new compiler vocabulary. Arbitrary token rewriting and Rust procedural macros would require a separate trust model.

## Rules for every step

- Inspect every branch, transitive call and quoted target that could **run during compilation**. Pure integer operations are the starting allowlist. A runtime Rust binding, even a deterministic checksum, earns no automatic permission. Distinguish emitting a runtime call from executing it now.
- Share today's 4,096 executed instructions and 64-call depth limit. Charge helpers and splices against the dictionary caps of 256 generated words and 16,384 generated instructions. Check projected sizes before allocating. Bound expansion depth and reject recursive expansion.
- Publish only after every check succeeds. A failed interactive submission must leave the previous dictionary, stack, output, storage, cached values and budget intact. Reuse cached captures only for an unchanged source prefix and identical dependencies. Invalidate on reset or replacement. Never persist a raw dictionary index across dictionaries.
- Gate each step on a small program with a predicted result, a rejected program with a useful location and a rollback test. Compare native, WASI, browser Wasm and both REPLs. Inspect generated Rust to ensure staging leaves only the intended runtime work.

## Questions for implementers

1. Which stack supplies 1 and which stack supplies 42 in the working example?
2. What would the affine example yield if the implementation popped captures in declaration order? Which input would hide that bug?
3. Why is copying a recipe different from copying a `String` on its data stack?
4. If a false branch calls a host wrapper during staging, where should the diagnostic originate?

Follow the [current contract](prototype-contract.md#phase-8-compile-time-expressions), [specializer](../../src/checker/dictionary.rs), [stage checker](../../src/checker/stage.rs) and [Phase 8 exercises](../learning/phase-8.md).
