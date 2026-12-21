# Synthesis trial controls

## Outbound boundary review before sampling

The pilot uses in-process GGUF inference. There is no HTTP client in the research driver. The only communication from the driver is a JSON exchange with its parent on standard input and output. The parent holds the restricted evidence and only passes system and user messages to the local model. The Rust search accepts a single goal and never takes an oracle argument. The separate scorer reconstructs an ordinary definition only after selection. The preflight exercises a known answer and a plausible incorrect answer on each oracle.

The installed native command has a separate explicit `solve --model` path. It compares the complete endpoint, provider, model and key variable name to a pin supplied outside the checkout. The project cannot set this process variable by itself. HTTPS is required except for a literal loopback address and port. The client disables redirects and bounds requests, bytes, completion tokens and elapsed time. The provider never receives an entire file, other definitions, comments, withheld cases, oracle cases or a raw error transcript. **User-supplied intent and shown literals are public to the selected provider.** Never include secrets in them. Trust includes the local process, its environment and any configured HTTPS proxy. No live credential is used by these controls.

The freeze covers the local pilot only. All 48 problems and scoring cases are synthetic and assistant-authored. Keep the private directory outside the repository with mode 0700. Check for overlap against practice, earlier trials, the primer and controls. Reserve these tasks from future evaluation and training. A formal run needs fresh human-authored oracles, independent review, an approved data policy and a new preregistration before any hosted request.

## Public regression suite

```sh
cargo build --release --locked --example synthesis_trial
python3 -m unittest discover -s tests/synthesis
```

The tests use synthetic responses. They need no weights or credentials. The reference data format is the `CONTROL` dictionary in [test_trial.py](test_trial.py). Supply one independent root goal per file, with any record definitions and helpers before it. `source` is the public specification with all assertions before splitting. `oracle` contains separate `test:` cases or laws. `known` and `mutant` are typed body lines. Use group names `arithmetic`, `ownership` and `structure`, and a unique lowercase ID for every item. The pilot supplies 16 records per group in a private `tasks.json` array.

## Run or replay a private pilot

Use an empty directory outside this checkout with permissions 0700. Place the new tasks there first. Supply the two previous private task files and any additional exclusions when freezing. The freeze rejects duplicate IDs, exact normalized text overlap, wrong group sizes, missing evidence and ineffective mutants. It cannot establish semantic novelty, model pretraining contents or human authorship. Inspect those independently.

```sh
python3 tests/synthesis/experiment.py freeze "$PRIVATE" "$PHASE14" "$PHASE14A"
python3 tests/synthesis/experiment.py collect "$PRIVATE" "$SMALL_GGUF" "$LARGE_GGUF"
python3 tests/synthesis/experiment.py review "$PRIVATE"
python3 tests/synthesis/report.py "$PRIVATE" "$SEAL" report.json
```

Keep the freeze digest printed by the first command as `SEAL` outside the data directory. The collection command requires the [pinned GGUFs and inference engine](protocol.json). Other commands use Python's standard library. The collector checks file digests and creates new files exclusively. Do not reuse a partial run. Use a clean directory for a registered replacement. Each condition gets a fresh model instance. Only identical prompt prefixes within a condition can reuse inference state. No previous response or solution lock feeds another condition.

The review command reconstructs requests, proposal order, lookup, checking, winner and scorer results. It requires the original timings but keeps them out of semantic equality. The report recomputes this review and exports counts and timing by anonymous position. Do not distribute the private evidence, which contains complete model outputs. The pilot protocol deliberately has no hosted collection path. The native CLI supports opt-in calls for individual goals. A future hosted trial requires a separately approved freeze, costs, data terms and human-reviewed material. See the [recorded pilot](../../docs/evaluations/phase-20d.md).

## Register a separate formal comparison

The pilot stays offline even if the shell contains a key. Only a new formal run with an explicitly authorized seal can contact the fixed OpenAI Chat Completions endpoint. The [public hosted controls](test_hosted.py) simulate all 480 cells using synthetic replies, including a successful decision. No live service was used for those checks. The in-process Python client for research has its own authorization and budget, separate from the native CLI.

Run the following preparation commands from the repository root. The default validates the proposed settings offline. `--exercise` uses the release helper with two public stub replies. Only `--check-access` reads a key and sends a GET for the exact snapshot. Neither flag can generate a completion.

```sh
python3 tests/synthesis/experiment.py prepare tests/synthesis/openai-profiles.json --exercise --check-access
python3 tests/synthesis/experiment.py prepare tests/synthesis/openai-exploratory.json --exercise
```

The formal file names both pinned local models and one dated primary. Each has an integer completion cap from 1 to 48. Local profiles retain greedy decoding. Hosted profiles can omit temperature or set it to zero, and may specify reasoning effort for a compatible model. Review parameter support separately. Generation overrides affect the actual request, budget reservations, restricted log and replay. The freeze embeds all selected profiles. Subsequent edits to the input file apply only to new freezes. The pilot keeps its original protocol and historical replay format. An exploratory file is refused by formal registration.

For a formal comparison use a fresh restricted directory with 48 new tasks. Require independent human-written oracle cases and human review of each positive and mutant. Place the private review record in `approval.json` alongside `tasks.json`. Keep a separate record of the reviewers, pricing, authorization and applicable data terms. The tool verifies the recorded attestations and digests. Authorship and permission still require human judgment.

| Required field | Meaning |
| --- | --- |
| `primary` | Exact registered model ID, currently `gpt-4.1-2025-04-14` |
| `human_oracles`, `independent_review`, `data_terms_approved` | Each must be true before registration |
| `reviewed` | One `trial.digest(task)` value per reviewed complete task, in order |
| `max_usd` | Approved positive whole-dollar ceiling for the entire comparison |
| `input_nusd`, `output_nusd` | Current positive integer nanodollars per token, including any applicable premium |

The commands below require all three earlier restricted task files for overlap checks. Validate the externally retained seal, destination, prompt policy and costs before authorizing collection. Expose `OPENAI_API_KEY` through the trusted runtime for an explicitly requested metadata lookup or authorized collection. Never put it in a file or pass it as an argument.

```sh
python3 tests/synthesis/experiment.py freeze "$PRIVATE" "$PHASE14" "$PHASE14A" "$PILOT" --formal --profiles tests/synthesis/openai-profiles.json
# Only after review of the new seal and explicit approval for paid requests
python3 tests/synthesis/experiment.py collect "$PRIVATE" "$SMALL_GGUF" "$LARGE_GGUF" --authorize-hosted "$SEAL"
python3 tests/synthesis/report.py "$PRIVATE" "$SEAL" report.json
```

The research transport accepts a 16 KiB request, reserves 17,000 prompt tokens and the registered output cap at the registered rates before each dispatch, then charges reported use against one ledger across B, C and D. It limits responses to 64 KiB, sets a 12-second socket timeout, rejects late replies, checks the returned model and usage, and never follows redirects or retries. Estimated fees assume the registered prices and ignore discounts. Configure a provider-side ceiling as well. A transport failure interrupts collection. Preserve the incomplete evidence for investigation and treat the decision as indeterminate. A fresh registration is needed to repeat the trial. Only the preregistered primary D condition can earn a go.
