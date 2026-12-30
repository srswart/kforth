# Foundations · Think in Forth

Open `kforth-learn.html` to start the live course. The file includes all six notebooks, the bowling lab, and the knotforth engine. Run a cell, change one decision and compare the result. Each cell starts fresh. Each notebook ends with a word to repair and three visible checks. You can also open any lesson directly from the index.

| Order | Notebook | What you will do |
| --- | --- | --- |
| 1 | Read the stack | Price three tickets, keep a payment underneath the calculation, then give change when the operands arrive in the other order. |
| 2 | Factor a word | Name the four-coin ticket price and reuse it in checkout. Follow a receipt number through a call. |
| 3 | Test a decision | Run two passing examples, add the missing equality case, and repair the booking fee at 12 coins. |
| 4 | Borrow an owner | Compare copying an integer with cloning a string. Trace a loan to the return stack and use an exclusive loan to stamp a ticket. |
| 5 | [Handle a typed result](tagged-enums.md) | Inspect a valid zero, a syntax error and an out-of-range decimal. Repair the reply for overflow. |
| 6 | [Tell a missing score from zero](options.md) | Look up two players, match an empty label, and repair a generic fallback for scores and labels. |
| Lab | [How many pins are left?](bowling-notebook.md) | Apply those ideas to a different problem. Review a proposed roll, inspect the saved pins, export a Wasm word, and take the project into the cockpit. |

**New to Forth?** Start with the first lesson. If stack effects and factoring are already familiar, start with **Borrow an owner** and continue to the bowling lab. Each notebook has an **Inside knotforth** explanation and a separate worked answer for each experiment. [Worked traces and self-checks](foundations-answers.md)

## Open the course from a checkout

With the [browser build prerequisites](../development.md#browser-playground) in place, run `python3 web/build.py`. Open `target/kforth-learn.html` directly, or serve the static directory:

```sh
python3 -m http.server 3000 --bind 127.0.0.1 --directory target/playground
```

Visit [the path overview](http://127.0.0.1:3000/learn.html). A URL ending in `#stack`, `#words`, `#decisions`, `#ownership`, `#results`, `#options` or `#bowling` opens that notebook. Learning path, Next and the browser Back button preserve edits and checks in the open page. Reloading starts a fresh visit. The bowling notebook offers downloads of the project source and emitted Wasm.

## Continue in another direction

- To **build an application**, initialize a project, declare an open goal, and try the terminal exercise. [From a new project to a callable word](terminal-projects.md)
- To **follow the implementation**, trace a definition into the checker and Rust emitter, then compare the interactive and compiled stacks in the browser. [Source to checked word](README.md#1-from-source-text-to-a-checked-word) · [Two Wasm instances](phase-17.md)
- To **study how knotforth was built**, start with the ownership decisions in the language contract and use the roadmap to find the corresponding advances. [Language contract](../tech-direction/prototype-contract.md) · [Project roadmap](../roadmap.md)
