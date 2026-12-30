# Using knotforth in Zed

Zed is the first supported knotforth editor. Install the [development extension](../../editors/zed) from a source checkout. It is not published in the extension catalog. The Rust extension runs as a Wasm component inside Zed. It starts the native `kforth` command for diagnostics and, on explicit request, interpreter debugging.

## Install on your laptop

Use a recent Zed, Git, Python 3.10 or later and stable Rust installed with rustup. The walkthrough was checked on Linux with Zed 1.33.0. From the root of the checkout on `master`, run the following.

```sh
git pull --ff-only origin master
python3 install.py --zed
```

On Windows, use `py -3 install.py --zed`. The installer verifies the command, REPL and presence of both editor services before replacing a managed binary. It prints the extension folder. You choose whether to install it in Zed. Existing editor settings are left alone.

1. Follow the installer's PATH instructions. Restart Zed so it picks up the login environment. In a new Zed terminal, check `rustc --version`, `cargo --version` and `kforth --help`. The help must list both `lsp` and `dap`. Older builds can also report `0.12.0`.
2. In the command palette, search for **Install Dev Extension**. Select the **`editors/zed` directory** containing `extension.toml`. Keep the checkout in place. Zed builds the component, fetches the pinned grammar and compiles it. The first build needs network access, including Git read access to this repository. Zed can install the `wasm32-wasip2` target and WASI SDK automatically.
3. Open the repository **root** in Zed so it finds [the library map](../../.zed/kforth.json) and [the debug scenarios](../../.zed/debug.json). Review the project before trusting it. In Restricted Mode the grammar can highlight a file and Zed withholds language server startup. Trust only your intended worktree.

The extension discovers `kforth` on the worktree PATH. Use an installation outside the worktree. Alternatively set absolute paths in **user** settings, changing both examples to the installed executable.

```json
{
  "lsp": { "kforth": { "binary": { "path": "/home/me/.local/bin/kforth" } } },
  "dap": { "kforth": { "binary": "/home/me/.local/bin/kforth" } }
}
```

## First walkthrough

1. Open [loan.kf](../../examples/zed/loan.kf). The status bar should say **kforth**. On line 5 replace `len nip` with `swap drop len`. Hover over `drop` to see **cannot drop a borrowed String**. Undo and save. The red underline clears. Opening the file never runs `main`.
2. Open [combined.kf](../../examples/library/combined.kf). Use **Go to Definition** on `Triple::scale` on line 7. Expect [triple.kf](../../examples/library/triple.kf), line 4. The neighboring `Double::scale` goes to [double.kf](../../examples/library/double.kf). The same suffix has different owners.
3. Return to `loan.kf` and put the cursor on line 5. Use **Toggle Breakpoint** in the command palette. Start a debug session (F5 with the tested keymap) and select **kforth · Loan and return stack**. The first pause is on entry. Continue to `len`.
4. Select **Variables** and expand **Data stack** and **Return stack**. The data stack shows a shared reference above `"café"`. The return stack holds 4. **Step Over** once. The reference becomes the byte count 5. Continue. The debug **Console** prints `[ 9 ]`. Repeating the run and choosing **Stop** at the breakpoint discards the result.

Try **kforth · Guard** for [three visits to `share`](../learning/phase-20.md#102--why-did-this-reference-expire) or **kforth · Combined libraries** for `[ 20 ]`. Save the caller and libraries before launching. Stop and relaunch after editing a paused program. The [debug adapter](debug-adapter.md) supports the checked interpreter, read-only inspection and a single visible thread. It rejects attach, arbitrary evaluation and compiled targets.

## Run tests and laws

With a Phase 20B build, open [contracts.kf](../../examples/contracts.kf). Replace `max` with `min`. Opening, editing and requesting diagnostics only check the source. Open Zed’s code actions and choose **Run kforth tests and laws**. The command runs the current root with its attached libraries and seed 42. A failure is marked `kforth test`. Clients supporting related information also get a link to the caller. Repair the source and the previous result clears. Request the action again to rerun.

The service advertises `kforth.test`. Use the arguments supplied by the code action, which identify the URI, document version and workspace revision. An edit invalidates a previous action. Pull clients can request a fresh diagnostic report after the command. For a different seed, use `kforth test examples/contracts.kf --seed 99` in the terminal.

The local grammar recognizes law signatures. The development extension keeps its published grammar pin until the new grammar is published. The [stdio transcript](../../tests/lsp.rs) exercises the server independently of editor installation.

## Inspect a goal

With the local Phase 20C build, [solve the sample](../development.md#solve-a-goal-offline). Open both `goal.kf` and its sibling `kforth.solve.lock` in Zed. Make sure both use the knotforth language server. Reopen the lock after an external solve if the editor still has old text. The server works from the documents the editor sends it. A project lock stored away from the source URI will not attach automatically.

Hover over `limit` in `clamp` to inspect provenance. Go to Definition can offer the specification and saved body. Changing an example or corrupting the lock removes the body location. Restoring both documents restores it. Passive analysis checks the specification, vocabulary and body statically. Choose **Run kforth tests and laws** to verify behavior. No edit triggers a search.

`cargo test --test lsp solution_document` checks the protocol. The development grammar in this checkout covers goals. The published grammar revision remains pinned until the new source is available upstream.

## Use another project

Standalone `.kf` files need no library settings. For multiple files, put a strict JSON object in `.zed/kforth.json`. Each caller lists all of its dependencies, including transitive ones. Paths use forward slashes relative to the root.

```json
{ "app.kf": ["lib/base.kf", "lib/math.kf"] }
```

The [extension](../../editors/zed/src/lib.rs) reads each distinct attachment once at initialization, up to 64 libraries and 64 KiB of text in total. The [language server](language-server.md) checks live edits against these texts. Restart the language server after changing the map or closed files. This explicit list does not verify a package lock. Use `kforth check --project DIR` for locked projects.

For debugging, add a matching entry to `.zed/debug.json`. Use the same library set. The adapter reads saved files at launch and accepts 64 KiB of linked input including the caller.

```json
[
  {
    "label": "Debug app",
    "adapter": "kforth",
    "request": "launch",
    "cwd": "$ZED_WORKTREE_ROOT",
    "program": "app.kf",
    "libraries": ["lib/base.kf", "lib/math.kf"],
    "stopOnEntry": true
  }
]
```

## Troubleshooting and removal

- **No highlighting.** Check the `.kf` suffix and the extension build log. Zed needs the directory containing `extension.toml`. A Rust compiler available only in one shell may be missing from the editor's login PATH. Use `rustup target add wasm32-wasip2` if needed.
- **Grammar fetch denied.** Ensure Git can read `https://github.com/srswart/knotforth.git` over HTTPS. For local development you can copy the extension directory elsewhere and set only `[grammars.kforth].repository` in the copy to a `file:///` URL for your local Git checkout containing the pinned commit. Keep `rev` and `path` unchanged. This was the local checkout used for the Linux walkthrough.
- **Highlighting without diagnostics.** Check worktree trust, the server log and the installed executable. From the checkout run `python3 -B examples/lsp.py`, `python3 -B examples/navigation.py` and `python3 -B examples/dap.py`. Each starts a real client and exits. The server commands alone wait for protocol messages.
- **A fast stop appears to be running.** Update the CLI as well as the extension. Zed 1.33 can handle a resume reply after processing the next stop. For clients identifying as `zed` the adapter allows 25 ms between that reply and an immediate new stop. This timing workaround does not synchronize the two processes under arbitrary load.
- **Update or uninstall.** Rebuild the development extension after pulling changes and rerun `python3 install.py --zed` to update the CLI. To remove editor support, uninstall the knotforth dev extension in Zed. Remove any optional settings and tasks you copied. The CLI remains usable. Remove it separately with `python3 install.py --uninstall` using the original `--prefix` if applicable.

## Optional terminal tasks

Merge [these tasks](../../examples/zed/tasks.json) into `.zed/tasks.json`. In **task: spawn** search for `kforth`. Check a saved file or start the REPL. From the repository root the library REPL also supports `main` for `[ 20 ]`, and the Cargo task opens the terminal stepper. Tasks run shell commands, so use them only in trusted projects.

See [Zed's development setup](https://zed.dev/docs/extensions/developing-extensions), [language extensions](https://zed.dev/docs/extensions/languages), [debugger extensions](https://zed.dev/docs/extensions/debugger-extensions) and [debug scenarios](https://zed.dev/docs/debugger).

## Recorded session

These are selected fields from two local stdio traces captured in Zed 1.33.0 on Linux. A test relay forwarded the frames to the installed command. Directory prefixes, unrelated fields, repeated scope queries and intermediate keystrokes are omitted. The protocol paths in this run included a directory named `demo project`. The final walkthrough also ran with both services connected directly.

```text
Zed      initialize                   libraries[file:///…/demo%20project/examples/library/combined.kf]
Zed      textDocument/didChange       loan.kf, version 13
kforth   publishDiagnostics            version 13, cannot drop a borrowed String
Zed      textDocument/didChange       loan.kf, version 14
kforth   publishDiagnostics            version 14, []
Zed      textDocument/definition      combined.kf, line 6, character 16
kforth   result                       triple.kf, line 3, characters 8 through 12
Zed      textDocument/didOpen         triple.kf
```

```text
Zed      initialize                   clientID zed, adapterID kforth
Zed      launch                       …/demo project/examples/zed/loan.kf, stopOnEntry true
kforth   initialized
Zed      setBreakpoints               line 5
kforth   response                     verified true, line 5, column 5
Zed      configurationDone
kforth   stopped                      entry, main, line 3
Zed      continue
kforth   stopped                      breakpoint
Zed      stackTrace, scopes, variables
kforth   data and return              &String → slot 2, "café"     / 4
Zed      next
kforth   stopped                      step, line 5, column 9
Zed      stackTrace, scopes, variables
kforth   data and return              5, "café"                   / 4
Zed      continue
kforth   output, exited, terminated   [ 9 ], exit code 0
Zed      disconnect
```

LSP uses zero-based lines. This DAP client requests one-based lines. In a separate run, `terminate` at the breakpoint produced a response and `terminated` with no result. A late `threads` refresh can arrive between termination and disconnect. The adapter now returns an empty list. The [pipe test](../../tests/dap.rs) exercises that ordering.
