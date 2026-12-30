# From a new project to a callable word

## Start with the offline exercise

```sh
kforth project init hello
cd hello
kforth test --project .
kforth repl --project .
```

Enter these lines one at a time. Predict the stack after the last line.

```forth
main
goal: bump ( i32 -- i32 ) "Add one to the input." using: 1+ T{ 4 bump -> 5 }T ;
goals
solve bump
4 bump
```

<details><summary>Trace the two calls</summary>

The starter defines `main` and tests its result. Opening the project loads that definition; entering `main` pushes 42. Declaring a goal records the signature, intent, permitted vocabulary and example. At this point `goals` shows an open goal and `bump` has no executable dictionary entry. Offline search finds `1+`. After checking succeeds, the session installs the word. At runtime `4 bump` consumes 4 and leaves 5 above the earlier 42. The final stack is `[ 42, 5 ]`.

Try the counterexample in a fresh session: declare the goal, then enter `4 bump` before solving. The REPL reports an unknown word, and the failed submission leaves the previous stack intact. An ordinary Forth colon definition supplies a body immediately; a knotforth goal lets you specify a word before choosing its body.

</details>

## Take the installed guide to another target

Run `kforth init targets`. In that scratch project, replace `main.kf` with the first program from the installed `llm-guide.md`. Predict what the native executable prints and what JavaScript receives from `square(4)`. Use the build and run commands in the [application guide](../llm-guide.md) to check. Then replace `dup *` with `abs` and try `kforth check --project .` followed by `kforth test --project .`.

<details><summary>Compare the targets and diagnose the change</summary>

The native host calls `main`, which pushes −3 and squares it, so it prints 9. A JavaScript host calls the exported word directly and supplies 4, so it receives 16. The replacement consumes one integer and produces one integer, so the checker accepts it. Two assertions then fail: the absolute values are 3 and 4 where the tests expect 9 and 16.

</details>

## Set up project models

From the project directory, run `kforth model setup`, or press **F2** in the cockpit. Both show the configured port, the model IDs they find, and whether the standard key variables are set in the current process. New native projects seed an OpenAI or Anthropic profile when its standard key is present and the project has no existing model configuration.

| Provider | What setup fills in | What you supply |
| --- | --- | --- |
| LM Studio | The loopback Chat Completions endpoint, model IDs, and loaded or downloaded status where available | Start the Developer server. Load a downloaded chat model before generating. The default port is 1234. Enter `port 8080` in setup for a different port. If discovery requires authentication, enter `lmstudio` and supply the server’s exact model ID manually. |
| OpenAI | Official Chat Completions endpoint, GPT-5.5 preset, and `OPENAI_API_KEY` status | Set the key privately in the shell. Enter `list openai` for the model IDs visible to that key, or enter `openai` and supply another chat model ID. [OpenAI API keys](https://platform.openai.com/api-keys) |
| Anthropic | Official Messages endpoint, Claude Sonnet 4.6 preset, and `ANTHROPIC_API_KEY` status | Set the key privately in the shell. Enter `list anthropic` for the returned catalog page, or enter `anthropic` and supply a Messages model ID. [Claude Console](https://platform.claude.com/) |

Pick a row or type its number. Accept or edit the model ID, then choose a project profile name such as `local-qwen`. The profile name is what you select in the cockpit. The provider receives the model ID. Setup prints one shell export with a line for each reviewed model. Verify the provider, URL, model ID and key variable on each line. Include the entries you want to keep, then launch knotforth from that shell. For an unauthenticated LM Studio server, the knotforth client accepts `export LM_STUDIO_KEY=local-demo`. An authenticated server needs its actual token in that variable.

To populate an existing project in one command, run `kforth model setup --project . --defaults`. This adds detected local language models and hosted presets whose key variables are present. Existing named entries and their comments survive. A legacy flat file stays intact. To migrate it deliberately, place `[models.original]` above its fields and select `original` in callers that previously relied on implicit flat configuration.

**Try it.** In a disposable project, start setup, select OpenAI, accept the proposed model ID, name the profile `practice`, and inspect the preview. Predict what is on disk before typing `yes`. Save and run `kforth model inspect practice` inside the project. Repeat under the same name with another ID. What must happen to the first entry? Compare with the [worked answer](cockpit-answers.md#add-a-model-without-generating-a-word).

### Trust two models in one session

For example, a project with the `gpt-5.5` and `qwen/qwen4-35b-a3b` profiles can use the following shell setting. Substitute the actual model IDs and endpoints you reviewed. Keep the line break inside the quotes.

```sh
export KFORTH_MODEL_TRUST='openai https://api.openai.com/v1/chat/completions gpt-5.5 OPENAI_API_KEY
openai http://127.0.0.1:1234/v1/chat/completions qwen/qwen4-35b-a3b LM_STUDIO_KEY'
kforth cockpit --project .
```

Use **g** on a pending word and choose either model. Each generation checks for a complete matching line. A later export replaces the list for subsequently launched processes. To revoke a model, remove its line and relaunch.

**Predict and check.** Would the second entry still match if you changed just its key variable to `OPENAI_API_KEY`? No. The model and endpoint match the second line, but the key variable belongs to the first. The client rejects the request before dispatch. To try switching models using only recorded responses, build the native CLI and run `python3 tests/cockpit_terminal.py target/debug/kforth`.

## Generate the same word with your selected LLM

For the LM Studio instance used in the live check, place this profile in `hello/kforth.solve.toml`. If that file already contains named profiles, add the table alongside them. Substitute the model ID that your server actually lists.

```toml
[models.local]
provider = "openai"
endpoint = "http://127.0.0.1:1234/v1/chat/completions"
model = "qwen4-35b-a3b-mlx"
key_env = "LM_STUDIO_KEY"
legacy_max_tokens = true
repl_max_tokens = 2048
```

Set the trust pin in your shell. The example LM Studio server accepts a placeholder credential; for an authenticated server set the named variable privately to its actual key.

```sh
export LM_STUDIO_KEY=local-demo
export KFORTH_MODEL_TRUST='openai http://127.0.0.1:1234/v1/chat/completions qwen4-35b-a3b-mlx LM_STUDIO_KEY'
kforth repl --project .
```

```forth
goal: bump ( i32 -- i32 ) "Add one to the input." using: 1+ T{ 4 bump -> 5 }T ;
.ai bump local
4 bump
see bump
```

The verified live run reported `+ 1+` and then `[ 5 ]`. The provider sees the public goal request. The compiler checks the proposed stack effect and examples before installing it. A failed request leaves the goal open. Successful definitions live in this session; copy the checked definition into `main.kf` to keep it across reloads.

Use `.ai bump` with a profile selected by `KFORTH_MODEL`, or with the existing flat configuration. A standalone or bundle terminal reads provider settings from its working directory. A directory project reads them from its project root. Each explicit generation permits up to eight calls within 120 seconds. The output cap uses `repl_max_tokens` (1–2,048), then the profile's `max_tokens`, then 2,048. Offline `solve bump` stays available. See the [provider setup](../development.md#inspect-a-provider-before-generating) for hosted configurations and discovery.
