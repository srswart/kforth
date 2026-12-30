# Evaluate a knotforth answer

Use Python 3.12 from the repository root. The evaluator runs the import-free v0.12.0 browser interpreter from `f5e5979` directly in Wasmtime. The [development guide](../../docs/development.md#browser-playground) covers Rust setup.

```sh
python3 -m venv target/eval
. target/eval/bin/activate
python -m pip install -r tests/evaluation/requirements.txt
python web/build.py
python tests/evaluation/score.py
python tests/evaluation/test_score.py
```

The single `score.py` command replays [public controls](controls.json) in both orders. It prints each recorded sample's score and the first failed probe. The deliberately broken responses are expected to fail. A wrong verdict, invalid reference or failed rollback stops the run. Compare the two `gap` programs from public W25. Here we test their arithmetic only. Passing the probes cannot demonstrate that a program actually ran two workers.

## Record format

The input is a JSON array of records like those in `controls.json`. Remove `controls` for private trials. Keep these three kinds of data separate.

* `task` has a unique `id`, `skill` and human-readable `prompt`. Include `source` for a trace, diagnosis or repair. For repair and writing supply the requested `word` and `effect`. The prompt builder only renders the visible fields and the fixed instructions.
* `key` has an independent `answer` for predictions or a checked `reference` and at least two `probes` for definitions. Each probe has an `input`, the complete expected `stack` in bottom-first order, and optional `output` and `error` fields. An integer cell is a JSON integer. Other cells use the interpreter's type and displayed value. Tasks requiring image or buffer content must expose it through separate reads. Display summaries cannot establish content equality.
* A private response line records the task ID, attempt, exact question, raw completion and finish reason. The separate score records checker acceptance for definition tasks, success, failure category and, where applicable, the input, actual and expected data for the first failing probe. UTF-8 strings compare exactly, including trailing spaces and line feeds.

The integer trace format rejects booleans and floats. Diagnosis uses a closed set of labels. `copy` and `loan` distinguish duplicating an owner from conflicting with a live borrow. `type` covers other checker failures including lookup and stack effects. The syntax classifier covers the tested parser diagnostics. Review new wording before extending the task set. Code may include helpers. One surrounding Markdown fence is allowed. No prose removal or program repair is performed by the scorer.

## Containment and limits

No candidate is executed as Python, sent to a shell or built by Cargo. Wasm cannot import files, sockets, time or processes. Each probe gets a new instance and reloads the candidate. Interpreter state persists only between the definition and that probe. A dedicated control checks rollback by reading a cell and stack after a rejected edit. Execution is sequential because the deadline clock belongs to the engine.

| Limit | Per submission |
| --- | --- |
| Source | 4,096 UTF-8 bytes |
| Linear memory | 32 MiB per instance |
| Execution | 12 million Wasmtime fuel units and a two-second epoch deadline |
| Program text output | 8,192 bytes under the knotforth session rules |
| Entire JSON response | 256 KiB |

A budget timeout fails the attempt. Unexpected traps, broken controls, invalid records, incomplete logs and mismatched hashes invalidate replay. A missing completion returned as an empty string counts as a failed attempt. An inference exception stops collection. Never compute a headline score from a partial log.

## Phase 14A matched comparison

Use the same Python environment as above. Run `python -m unittest discover -s tests/evaluation` for the original scorer and the additional controls. These exercise all examples in the [short lesson](primer.json) and reject incorrect stacks, diagnoses, output, duplicate answers, broken definitions that already pass, changed questions and incomplete logs.

The [comparison runner](compare.py) reads a fresh set in the private record format. It reuses the original protocol for the small reference model, changes three fields identifying the larger checkpoint, and appends the same rendered lesson to either system prompt when requested. The original scorer and Phase 14 logs remain usable. No attempt receives an earlier completion.

```sh
python tests/evaluation/compare.py freeze "$PRIVATE"
python tests/evaluation/compare.py run "$PRIVATE" --arm small --weights "$SMALL"
python tests/evaluation/compare.py run "$PRIVATE" --arm small_lesson --weights "$SMALL"
python tests/evaluation/compare.py run "$PRIVATE" --arm large --weights "$LARGE"
python tests/evaluation/compare.py run "$PRIVATE" --arm large_lesson --weights "$LARGE"
python tests/evaluation/compare.py score "$PRIVATE"
python tests/evaluation/compare.py replay "$PRIVATE"
```

Freeze requires the exact [pinned Wasm file](comparison.json) and an owner-only directory outside the repository with `tasks.json`. Use `llama-cpp-python==0.3.16` and the specified GGUF files for generation only. Each command creates its log once. A failed or interrupted trial must be set aside. Replay verifies the saved inputs, response order, question text, full item scores, totals and digests without inference. The sealed archive includes the interpreter, so no rebuild is needed for replay.
