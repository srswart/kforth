# Local language server

Launch `kforth lsp` or `kforth lsp --stdio` as a subprocess for knotforth documents. Use `kforth` as the language ID. The native executable speaks JSON-RPC 2.0 over standard input and output. It opens no socket, never reads a file named by a URI and never calls a program entry point. The normal checker still evaluates bounded compile-time expressions. Diagnostics and navigation share one checked snapshot.

## Try a session

From a checkout with Rust and Python 3, run the [sample client](../../examples/lsp.py).

```sh
cargo build --locked
python3 examples/lsp.py target/debug/kforth
python3 -B examples/navigation.py target/debug/kforth
```

With an installed command on PATH, use `python3 examples/lsp.py`. The [recording](../../tests/fixtures/lsp-loan.jsonl) contains client messages, one JSON object per line. The client adds the headers, flushes each frame, waits for the expected responses and verifies a clean exit. See [Lesson 99](../learning/phase-20.md#99--what-clears-an-editor-error) for a walkthrough.

The [navigation client](../../examples/navigation.py) opens two callers, follows qualified words and compares the checked effects of a generic word. See [Lesson 100](../learning/phase-20.md#100--which-word-did-i-call) to predict its replies.

## Connection

- Encode JSON as UTF-8. Send `Content-Length: N\r\n\r\n` followed by exactly N body bytes. The [transport](../../src/tooling/wire.rs) accepts at most 8 KiB of headers and 8 MiB per input body. Malformed JSON within a complete frame returns `-32700`. Lost frame boundaries, duplicate lengths and oversized or truncated input terminate the connection. Human-readable process errors go to stderr.
- Send an `initialize` request with `params.capabilities`, then an `initialized` notification. The server selects the first supported entry in `general.positionEncodings`, defaulting to UTF-16. UTF-8, UTF-16 and UTF-32 use zero-based byte, code-unit and scalar positions respectively. See [workspace revisions](prototype-contract.md#editor-workspace-revisions).
- Use `textDocument/didOpen`, `didChange` and `didClose` notifications. Versions are signed 32-bit integers that increase within one open lifetime. A change array applies in sequence to a temporary copy. A missing range means full replacement. Both ends of a range must be valid text boundaries. The server ignores obsolete versions. A malformed edit clears affected diagnostics and sends a `window/logMessage` warning. Resume with a higher-version full replacement, or close and reopen. A stale range cannot repair a lost base.
- Send a `shutdown` request, wait for a null result, then send the `exit` notification. Exit before shutdown returns a failure status. Requests before initialization receive `-32002`. Invalid requests, unknown methods and invalid request parameters receive `-32600`, `-32601` and `-32602` respectively. Unknown notifications are ignored.

## Libraries and synchronization

Standalone files require no configuration. To share sources, supply knotforth-specific `initializationOptions` in the initialize parameters. This example gives two callers access to one module.

```json
{
  "libraries": {
    "file:///app.kf": ["file:///math.kf"],
    "file:///other.kf": ["file:///math.kf"]
  },
  "sources": {
    "file:///math.kf": "module: Math pub : twice ( i32 -- i32 ) 2 * ; ;module"
  }
}
```

Open each caller with `use: Math : main ( -- i32 ) 4 twice ;`. Removing `pub` in an open `math.kf` makes both calls invalid. Closing the library discards that overlay and restores the supplied source. Include every transitive attachment in a caller’s list, as for `--lib`. Supply the same URI string in every message referring to the same file. An attached library is checked in its caller’s graph while that caller is open. List a library as a caller too if it has its own independent graph.

These options describe ordinary attachments. The client supplies the sources. No project discovery, lock update or package resolution occurs. Use the [locked project CLI](packages.md#locked-projects-in-the-cli) to verify pinned dependencies. The default synchronization mode accepts incremental and full changes. Set `initializationOptions.fullSync` to `true` to advertise and require only full replacements.

## Inspect an open document

All three requests work in push and pull sessions. Supply an open URI and a position in the negotiated encoding. For example, after opening `combined.kf` with the sources in the navigation client, send the following request body.

```json
{"jsonrpc":"2.0","id":7,"method":"textDocument/definition","params":{"textDocument":{"uri":"file:///combined.kf"},"position":{"line":5,"character":15}}}
```

The result identifies `file:///double.kf`, line 3, characters `[8, 13)`. Change the request line to 6 and the result identifies `file:///triple.kf` at the same range.

| Request | Result |
| --- | --- |
| `textDocument/hover` | Plain text and the range of the word. Checked operands distinguish copies, moves and borrows. An ambiguous spelling lists its qualified candidates. No information returns `null`. |
| `textDocument/definition` | One source location, an array for a generated name (invocation first, template second), or `null`. Built-ins and bundled helpers have no workspace file. |
| `textDocument/completion` | An array of visible words with their declared effects. Each edit replaces the entire token, including its qualifier. Trigger characters are `:` and `.`. |

Lookup observes the imports and earlier definitions at the use site. In the example, a bare `scale` is ambiguous, both qualified names are available and neither private `factor` is offered. Completion filters names by scope and prefix. The checker still verifies the stack after the edit. Attached sources and closed dependency targets use the identities supplied at initialization.

If checking a body fails, a hover can fall back to the declaration, marked `declared`. For a missing final `;` or an unfinished qualifier such as `Double:` or `Double::`, the server can retry parsing for declarations while preserving the original diagnostic. The qualifier can receive a completion even before the first letter of the word. An unusable dictionary or an unresolved name has no jump target. A bad position, a closed document or a buffer awaiting a full replacement yields `-32602` for navigation. Requests can be cancelled or superseded just like pull diagnostics.

## Reporting and cancellation

By default the server sends `textDocument/publishDiagnostics` for each changed result or open version. Set `capabilities.textDocument.publishDiagnostics.relatedInformation` to `true` for links to earlier loans and generated names. Identical problems from multiple callers appear once per open file. When the primary file is closed, its caller gets the problem at the start of the document with the dependency identity in the message. Each publication replaces that URI’s previous list. Empty lists clear diagnostics, including on close.

Clients that want to request results explicitly can set `initializationOptions.pullDiagnostics` to `true`. In that mode the server advertises `diagnosticProvider` and returns a full report for `textDocument/diagnostic` on an open URI. Request affected documents again after dependency edits. Send `$/cancelRequest` with the request ID to cancel a pending request (`-32800`). An intervening edit or close supersedes outstanding requests (`-32801`). A second reader of the same snapshot can still finish when the first cancels.

Open and change notifications carry no request IDs. A newer revision automatically supersedes pending publication. A [single worker](../../src/tooling/lsp/mod.rs) checks the latest snapshot and checks for cancellation between callers. A running caller can finish. Its report must still match the active job and workspace before publication.
