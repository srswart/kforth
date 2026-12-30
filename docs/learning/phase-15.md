# Phase 15 · From a checked word to Wasm

## 67 · Catch a benchmark that measures a constant

In a fresh REPL, predict the stack after each line.

```forth
: square ( i32 -- i32 ) dup * ;
: calculate ( i32 i32 -- i32 ) + square ;
3 4 calculate
4 4 calculate
```

Would `: calculate ( i32 i32 -- i32 ) 2drop 49 ;` pass both tests?

<details><summary>Trace and evidence</summary>

The first call adds 3 and 4, duplicates 7 and multiplies the copies. The stack is `[ 49 ]`. The second leaves `[ 49, 64 ]`. Replacing the body with a constant would produce `[ 49, 49 ]`.

An optimizer can legitimately compute `3 4 calculate` during compilation when both inputs are fixed. Timing a loop over that specialized result would say little about the cost of operations on new numbers. [The benchmark](../../tests/perf/measure.mjs) supplies integers to the exported function at runtime. Run `node tests/perf/perf.test.mjs` to see why its answer check rejects a constant.

</details>

## 68 · Separate the build from the first call

Use `node tests/perf/run.mjs --report docs/evaluations/phase-15-baseline.json`. For `math`, predict whether taking a million warm calls out of a cold build-and-run would save more time than reusing a build directory.

<details><summary>Compare the stages</summary>

The cold CLI median was about 134 ms. The warm CLI median was about 19 ms. Their difference, 115 ms, exceeds the 15.8 ms median of the million-call batch. The times include different kinds of work. A saved artifact can skip the CLI entirely. A new browser still needs to compile and instantiate the module.

Try comparing the two batch ranges. A single fast or slow trial can tell the opposite story from a median. The [protocol](../tech-direction/wasm-performance.md) requires both a practical change and nonoverlapping ranges. The `repl` numbers include process startup, reading text, checking words and printing stacks, so they answer a different question.

</details>

## 69 · Which instructions move values?

Enter this word and call in the REPL. Predict the order of the subtraction.

```forth
: copies ( i32 i32 -- i32 ) 2dup * >r - r> + ;
7 3 copies
```

Which instructions would you expect a direct compiler to emit for `>r` and `r>`?

<details><summary>Follow the value IDs</summary>

The initial stack has values 7 and 3. After `2dup` it holds 7, 3, 7, 3. The product is 21. Moving 21 to the return stack exposes 7 and 3. Their difference is 4, and restoring the product gives 4 and 21. Addition yields 25.

A traditional Forth may implement both moves at runtime. Here the checker tracks which values are accessible and validates the return stack. The [direct emitter](../../src/backend/direct.rs) stores integer results in numbered Wasm locals. The subtraction reads the original two locals, and the addition reads the difference and product. Neither move needs a runtime instruction. Swapping the subtraction operands would give 17, a well-typed wrong answer. See the `copies` case in [the browser checks](../../tests/hosts.py).

</details>

## 70 · Make two machines agree about errors

Open `phase-15.html` in a binary kit. Choose **Signed division**. Predict the stack after `-17 5 /mod` and after the final `-`. Now select **Signed limit** and **Zero divisor**. Why does only one case trap?

<details><summary>Inspect the boundary</summary>

Truncating towards zero gives a quotient of −3 and a remainder of −2. The stack is `[ -2, -3 ]`. Subtracting yields 1. For the signed limit, `-2147483648 -1 /` should wrap to −2147483648. The raw Wasm `i32.div_s` instruction traps on that pair. The direct compiler widens both operands, divides as signed 64-bit integers and wraps the final quotient. A zero divisor still traps.

Try `1 32 lshift` in a clean REPL. knotforth rejects it. A bare Wasm shift would mask the count and produce 1. The direct compiler checks the count as an unsigned integer first, catching negative counts too. [The fixtures](../../tests/fixtures/direct.kf) and [host checks](../../tests/hosts.py) exercise the limit, traps and later calls to the same instance.

</details>
