# Using kforth in Zed

## Try it now

Zed can run the CLI in a task terminal. This checkout provides a [task list](../../examples/zed/tasks.json). The editor extension is still planned.

1. Install kforth with [the installer](../../README.md) or run `python3 install.py` from this checkout with Rust and Cargo available. In a Zed terminal, run `kforth --help`. Check for both `lsp` and `dap` if you want to try the protocol examples. Older builds may share the same version number.
2. Open the folder you trust. Copy [tasks.json](../../examples/zed/tasks.json) to `.zed/tasks.json` at its root. If that file exists, merge the objects into its array. If the terminal cannot find kforth, put its installation directory on PATH or replace the `kforth` command strings with the absolute executable path.
3. Open and save a standalone file such as [guard.kf](../../examples/guard.kf). In the command palette choose **task: spawn** and search for **kforth**. Run **Check current file**. Expect a report of two words. The task checks the saved file. For a caller that imports libraries, supply `--lib` arguments or use `kforth check --project DIR`.
4. Run **Open REPL**, enter `17 2 +` and expect `[ 19 ]`. This starts an empty session.

The other two [tasks](https://zed.dev/docs/tasks) assume the kforth source checkout is the worktree root. **Library REPL** opens the locked example. Enter `main` for `[ 20 ]`. **Step through current file** builds the terminal debugger with Cargo. With `guard.kf` open, enter `over` and then `continue` for `[ 5 ]`. This task executes the file. Run tasks only for trusted code. To remove these shortcuts, delete the four entries.

For a preview of what the editor would receive, run these from the checkout after installing the current command.

```sh
python3 -B examples/lsp.py
python3 -B examples/navigation.py
python3 -B examples/dap.py
```

## What the extension needs

The [language server](language-server.md) and [debug adapter](debug-adapter.md) run as separate native processes. The Zed extension supplies the following pieces.

| Piece | Work for a first Zed integration |
| --- | --- |
| File recognition | In `languages/kforth/config.toml` associate `kf` with kforth and configure its backslash line comments. Register a pinned Tree-sitter grammar in `extension.toml`. Test highlighting queries against stack effects, ownership words, modules and punctuation such as `>r` and `0=`. Grammar support is for editing. Keep type and loan checks in kforth. |
| Language server | Register `[language_servers.kforth]` for the same language name. Implement `language_server_command` to locate a trusted executable and run `kforth lsp --stdio`. Pass explicit library URIs and source text in `initializationOptions` for linked examples. Synchronize unsaved versions and surface diagnostics, hover, completion and definitions. |
| Debugger | Register `[debug_adapters.kforth]` with a required JSON configuration schema. Implement `get_dap_binary` for `kforth dap --stdio` and `dap_request_kind` for launch. Offer `program`, `cwd`, `libraries` and `stopOnEntry`. Save all inputs before starting a run. Add `dap_config_to_scenario` if supporting the New Process dialog. |
| Installation and checks | Package a development extension with a reproducible install and uninstall. Support an explicit executable path and a compatibility check. Refuse untrusted launches. Test a missing binary, cancellation, a repaired loan, navigation between libraries and inspection of both stacks in Zed. |

A `.zed/debug.json` scenario selects a registered adapter. A binary override by itself does not register one. **After installing a future extension** that names the adapter `kforth`, this is the intended scenario for the sample checkout.

```json
[
  {
    "label": "kforth · Guard",
    "adapter": "kforth",
    "request": "launch",
    "program": "$ZED_WORKTREE_ROOT/examples/guard.kf",
    "stopOnEntry": true
  }
]
```

Use [Zed's language extension guide](https://zed.dev/docs/extensions/languages), [debugger extension guide](https://zed.dev/docs/extensions/debugger-extensions) and [debug scenario reference](https://zed.dev/docs/debugger). [ADV-TOOLING-005](../../arrive/systems/081-freecast-core/advances/ADV-TOOLING-005.md) proposes VS Code as the first host. Zed could serve as that host using the same protocol tests.

The task commands have been exercised locally with substituted Zed variables. The interactive Zed walkthrough remains part of the editor advance.
