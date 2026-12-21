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

Try the counterexample in a fresh session: declare the goal, then enter `4 bump` before solving. The REPL reports an unknown word, and the failed submission leaves the previous stack intact. An ordinary Forth colon definition supplies a body immediately; a kforth goal lets you specify a word before choosing its body.

</details>

## Take the installed guide to another target

Run `kforth init targets`. In that scratch project, replace `main.kf` with the first program from the installed `llm-guide.md`. Predict what the native executable prints and what JavaScript receives from `square(4)`. Use the build and run commands in the [application guide](../llm-guide.md) to check. Then replace `dup *` with `abs` and try `kforth check --project .` followed by `kforth test --project .`.

<details><summary>Compare the targets and diagnose the change</summary>

The native host calls `main`, which pushes −3 and squares it, so it prints 9. A JavaScript host calls the exported word directly and supplies 4, so it receives 16. The replacement consumes one integer and produces one integer, so the checker accepts it. Two assertions then fail: the absolute values are 3 and 4 where the tests expect 9 and 16.

</details>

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
