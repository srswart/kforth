# How many pins are left?

Open the bowling notebook, run the first cell and turn seven fallen pins into a word that reports three standing pins. Edit any cell. Each run starts fresh. The definition of `pins-left` supplies the word used by the later tests, the roll proposal and the Wasm export. Changing that definition marks their earlier results stale.

From a source checkout, run `python3 web/build.py` with the playground prerequisites installed. Open `target/kforth-notebook.html` in a browser. This file contains the interpreter, checker and compiler and works offline. For a static website serve `target/playground/` and open `/notebook.html`. [Playground build instructions](../development.md#browser-playground)

## Try the lesson

1. Predict the result of `7 10 -`. Reverse the operands and compare the stacks. Turn the working expression into a word that accepts the number of fallen pins.
2. Add a test for a strike. Change the word so the test fails. Which later results can you trust after the edit?
3. Try the prepared roll proposal. What could happen to the rack even when the word returns the correct rejection code? Check the saved pins and repair the branch.
4. Follow the buffer loan onto the return stack. Which stack still holds an owner at the rejected `drop`? What happens if you consume the loan first?
5. Compile your current word. Call it with a new input and download the emitted Wasm. Export the source under **Continue in the terminal cockpit** to test your changes in an initialized project. Edits last for this page visit. Download the project before closing to keep the word, its tests and the proposal.

The proposal is a prepared teaching example and requires no provider or account. To try your configured model on an open goal in the terminal, follow the [terminal project exercise](terminal-projects.md). For the earlier one-rack project, follow the [cockpit walkthrough](cockpit.md).

## Compare your answers

The first subtraction leaves −3. With the word `10 swap -`, seven fallen pins leave 3, and ten leave 0. A correct return code can conceal a write. On the impossible four-pin roll the supplied proposal returns −2 and stores 11. Replacing the rejection branch with `drop -2` preserves the original 7. The accepted three-pin roll should store 10.

The buffer checker rejects the attempt to destroy the owner while its shared reference is on the return stack. Retrieving the reference, reading the length and discarding the owner leaves 4. The Wasm export wraps the current `pins-left` definition. Editing that word changes what a newly compiled module computes. The browser executes the emitted module in a fresh worker.

The [browser replay](../../tests/notebook.py) exercises all six cells offline, introduces a wrong implementation, repairs the proposal and loan, runs the downloaded module independently and tests the downloaded source with the terminal CLI. From the repository root run `cargo build --locked`, `python3 web/build.py` and `python3 tests/notebook.py` using the repository's Playwright environment.

In a separate engine check, running `123` and then the rejected buffer experiment returned the loan diagnostic along with the previous successful stack, [123]. The notebook displays the diagnostic alone for that cell.
