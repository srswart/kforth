# Can a checked word still be wrong?

Five experiments before [Phases 20A–20E](../roadmap.md#phase-20a). These exercises were first verified at `884d013`. Start a fresh `kforth repl` or `cargo run --locked --offline --quiet -- repl` for each block. Enter one line at a time. The top of the stack is on the right.

The examples run today. Phases 20A–20C support [test declarations](phase-20a.md), [contracts and laws](phase-20b.md) and [offline goal solving](phase-20c.md). [Model proposals and their evaluation](../tech-direction/specifications-and-synthesis.md#20d--model-requests-and-evaluation) remain planned. Predict each stack before reading the [worked answers](roadmap-20a-20e-answers.md).

## Experiment A

**What survives a failure?** The checker knows the number and types of the inputs to division. At runtime the divisor can still be zero.

```forth
42
"hé" string & len nip
1 0 /
.s
```

How many bytes does `len` count? Does the failed calculation leave its operands behind? The `T{ ... -> ... }T` runner needs a stronger rule than an ordinary prompt. What must it do after a passing assertion?

[Check A](roadmap-20a-20e-answers.md#answer-a)

## Experiment B

**What is a precondition worth?** A Forth effect traditionally describes stack use. kforth checks the types, yet this signature cannot express which bound is smaller.

```forth
: limit ( i32 i32 i32 -- i32 ) >r max r> min ;
5 0 10 limit 7 10 0 limit
0 10 <= 10 0 <=
```

Trace both stacks. Which call would violate the `requires{ lo hi <= }`? What would change if a law used the same comparison in `assume{ }`? Reduce the reversed bounds to a smaller counterexample while keeping their order reversed.

[Check B](roadmap-20a-20e-answers.md#answer-b)

## Experiment C

**Can the shortest answer win for the wrong reason?** Both bodies satisfy the same effect. Test a value below the interval first.

```forth
: limit ( i32 i32 i32 -- i32 ) >r max r> min ;
: guess ( i32 i32 i32 -- i32 ) drop nip ;
-3 0 10 limit -3 0 10 guess
5 0 10 limit 5 0 10 guess
```

Which values does the second word discard? Would the law “the result lies in range” disqualify it? Write a stronger property in words. Which observations may the proposed enumerator use for pruning?

[Check C](roadmap-20a-20e-answers.md#answer-c)

## Experiment D

**Which denominator changes the decision?** Imagine 48 goals and 29 correct solutions. In one trial there is one additional accepted answer, in another there are two. Every additional acceptance is wrong.

```forth
29 100 * 48 /
1 100 * 30 / 2 100 * 31 / 2 100 * 48 /
```

Which trial would clear the proposed 60% solved and 5% false-accept rule? What would go wrong with dividing every count by 48? Why should a real decision use exact counts?

[Check D](roadmap-20a-20e-answers.md#answer-d)

## Experiment E

**Can a saved answer change its meaning?** Treat `use-it` as a body retrieved twice from a cache. Reset simulates switching to a different project.

```forth
: tweak ( i32 -- i32 ) 1+ ;
: use-it ( i32 -- i32 ) tweak ;
4 use-it
reset
: tweak ( i32 -- i32 ) 1- ;
: use-it ( i32 -- i32 ) tweak ;
4 use-it
```

Compare the bodies of `use-it` and the declared effects of `tweak`. What can a digest of just the saved body establish? What must a capable host run again before trusting it?

[Check E](roadmap-20a-20e-answers.md#answer-e)
