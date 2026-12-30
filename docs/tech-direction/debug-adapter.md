# knotforth debug adapter

Run `kforth dap` or `kforth dap --stdio` from a [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/) client. One process serves one explicitly launched, checked interpreter run. For a terminal demonstration from a source checkout, use Python 3 and the [example client](../../examples/dap.py).

```sh
cargo build --locked
python3 -B examples/dap.py target/debug/kforth
cargo test --locked --test dap
```

[Lesson 102](../learning/phase-20.md#102--why-did-this-reference-expire) explains the trace. For Zed tasks and the extension plan see [Using knotforth in Zed](zed.md).

## Connection and launch

Send UTF-8 JSON in frames with `Content-Length: N\r\n\r\n` and N body bytes. The [shared transport](../../src/tooling/wire.rs) limits headers to 8 KiB and input bodies to 8 MiB. Stdout carries protocol frames only. A malformed frame or invalid JSON ends the connection. Each direction numbers its messages independently. Match a response to a request by `request_seq`. A failed request has `success: false` and a message.

1. Send `initialize` with `adapterID` set to `kforth`. Use local paths, UTF-16 columns and one-based lines and columns by default. Set `linesStartAt1` or `columnsStartAt1` to false for zero-based coordinates. The response advertises `configurationDone` and `terminate` support.
2. Send `launch`. The adapter reads the specified files and checks an expression or a zero-input `main` before execution. A successful response is followed by the `initialized` event. A rejected launch can be corrected and retried.
3. Send `setBreakpoints` once per source. Send `configurationDone` to begin execution. Use `threads` to request the single visible interpreter thread, ID 1.
4. At each `stopped` event request `stackTrace`, then `scopes` for a frame, then `variables` for a scope. Resume with `continue`, `stepIn`, `next` or `stepOut`. The successful response acknowledges the resume. The next stop can follow immediately. The [DAP specification](https://microsoft.github.io/debug-adapter-protocol/specification#Events_Continued) reserves `continued` for resumes the client did not request. Request `pause` while running to stop at a source boundary.
5. Wait for `exited` and `terminated` on normal completion or a trap. Send `disconnect` to close the process. To cancel earlier send `disconnect` directly, or `terminate` followed by `disconnect`. Cancellation emits `terminated` once and discards pending effects. Closing the input pipe at a stop also aborts the run.

A standalone file needs only `program`. For libraries provide the complete set of files in the launch arguments. Here the working directory of the adapter is the repository root.

```json
{
  "program": "combined.kf",
  "cwd": "examples/library",
  "libraries": ["triple.kf", "base.kf", "double.kf"],
  "stopOnEntry": true
}
```

Relative paths resolve against `cwd`. The default is the adapter's working directory. Supply at most 64 explicit library paths. The linked UTF-8 input is limited to 64 KiB. The default `stopOnEntry` is false. The adapter uses saved files. [LSP](language-server.md) edits stay in the language server. Save before launching. Use a trusted executable and trusted project. The adapter reads the files the client requests and executes checked knotforth on configuration.

## Breakpoints and source identity

For `examples/guard.kf` try these `setBreakpoints` arguments with the repository as the current directory.

```json
{
  "source": { "path": "examples/guard.kf" },
  "breakpoints": [{"line": 1}, {"line": 3}, {"line": 10, "column": 7}]
}
```

The comment is unverified. Line 3 resolves to `dup` at column 5. Line 10 column 7 selects the first `share`. The adapter chooses the first checked instruction at or after the requested column on that line. Verification establishes a site. Whether execution reaches it depends on control flow. Requests replace all breakpoints in that file. Send an empty array or omit both lists to clear it. At most 512 requests for sites fit in one message. Conditions, hit counts, logpoints, changed sources and unknown files are unverified.

The [source map](../../src/tooling/dap/source.rs) follows dependency order. It maps byte offsets back to local files, including library calls. `source` reads only the pinned launch texts by path and the embedded `standard.kf` by `sourceReference` 1. The adapter compares saved bytes when verifying breakpoints, starting, stopping, resuming and completing. On a mismatch, restart with a new process. It never remaps an old stop onto edited text.

## Inspecting a stop

A stop occurs **before** an operation. An active breakpoint takes priority over a step or entry at the same site. A step can stay on the same line. See the [interpreter contract](repl-contract.md#interpreter-debugging) for calls, loops and generated words. Use `startFrame` and `levels` to page frames, or `start` and `count` for variables.

| Scope | Contents |
| --- | --- |
| Data stack | Up to 32 values, top first. Caller frames show the prefix left behind by the call. |
| Return stack | Up to 32 saved values for the selected word, top first. |
| Tentative storage | First 32 declarations in the running candidate, including bounded buffer previews. |
| Execution | Pending output, remaining instructions, stack depths and declaration count. Generated frames also show the invocation, template and argument. |

Treat frame IDs and `variablesReference` values as opaque. They expire on resume. Fetch new ones even at the same source line. Leaf values are read-only with reference 0. Workers stay private. Stack displays expose summaries of owned values and loans.

Only success publishes program text as `output` with category `stdout`, followed by the stack as `console` and exit code 0. Traps discard tentative effects, report `stderr` with the last available location and exit with code 1. The [adapter](../../src/tooling/dap/mod.rs) rejects attach, arbitrary evaluation, writes and native or compiled Wasm targets. It has no exception stops, reverse execution or browser transport.
