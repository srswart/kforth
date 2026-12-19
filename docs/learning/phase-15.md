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
