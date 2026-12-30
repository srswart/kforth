# Phase 20D model review

**At the same 2,048-token limit, GPT-5.5 solved all six harder public controls on its first attempt. GPT-4.1 solved none.** One of the six GPT-5.5 answers passed the behavioral tests by bypassing the requested execution-token technique. The controls are public and assistant-authored. The formal comparison stands at **0/480 observations**, and Phase 20E remains on hold pending human-reviewed oracles and the formal decision.

## What the model profiles change

A profile in `kforth.solve.toml` selects a provider protocol, endpoint, model and credential variable. Each model proposes a Forth body. The same compiler, ownership checker and verification pipeline judge that body. Three advances cover [named selection, provider inspection and comparative evaluation](../roadmap.md#phase-20d-extension--configurable-model-profiles).

| Native command | What it does |
| --- | --- |
| `kforth solve example.kf --offline` | Enumerates locally. A plain solve also stays local, even when `KFORTH_MODEL` is set. |
| `kforth solve example.kf --model local` | Enumerates first and permits fallback to the named profile. Bare `--model` uses the environment-selected name or the legacy flat configuration. |
| `kforth model inspect local` | Shows the declared settings offline. Adding `--check-access` makes a separately trusted, read-only model-list request. |

The trust setting binds the protocol, exact endpoint, model and credential variable outside the project. Credentials stay in the runtime environment. Browser Wasm has no provider access. The native solve allows eight calls total and at most 128 output tokens per request, with byte and time limits. The public experiments used a separate harness that froze each cap before dispatch and recorded settings, request digests, returned model, usage and cost estimates. [Configuration and trust](../development.md#inspect-a-provider-before-generating) · [Evaluation harness](../../tests/synthesis/README.md)

OpenAI Chat Completions and Anthropic Messages have stub coverage. OpenAI also had authenticated model discovery and live public runs. Ollama, LM Studio, vLLM and future self-hosted models can use compatible Chat Completions endpoints. Azure OpenAI v1 and gateways require a compatible route, deployment and authentication. The public runs provide evidence for the two dated OpenAI snapshots.

## What the trials measured

**Local pilot.** On 48 synthetic goals split evenly across arithmetic, ownership and structured programs, enumeration solved 24. Qwen3-0.6B and Qwen3-1.7B each solved 0/48 alone and 24/48 when called after enumeration. Five of the 29 accepted bodies failed separate oracle tests (17.2%). Fallback stops at acceptance, so neither model saw those five. All 336 observed runs replayed exactly. The hosted trials below used different goals. [Local pilot results](phase-20d.md)

**Public OpenAI controls.** Each goal ran once in single-attempt mode and separately with repair enabled. A behavioral solve required acceptance by knotforth and correct outputs on the separate scoring cases. GPT-4.1 used `gpt-4.1-2025-04-14` at temperature zero. GPT-5.5 used `gpt-5.5-2026-04-23` with low reasoning effort and omitted temperature.

| Public goals | Snapshot | Output cap | Single attempt | Repair enabled |
| --- | --- | ---: | --- | --- |
| Easy (3) | GPT-4.1 | 48 | 3/3 | 3/3 |
| Easy (3) | GPT-5.5 | 48 | 2 truncated, 1 HTTP 400 | 3 truncated |
| Easy (3) | GPT-5.5 | 2,048 | 3/3 | 3/3 |
| Harder (6) | GPT-4.1 | 48 | 0/6 | 0/6 |
| Harder (6) | GPT-4.1 | 2,048 | 0/6 | 0/6 |
| Harder (6) | GPT-5.5 | 2,048 | 6/6 | 5 solved, 1 transport failure. A separate rerun of that case scored 0/1. |

On the two increment variants and add-seven control, all five GPT-5.5 responses at the low cap exhausted their allowance on reasoning before returning a body. At the higher cap it produced the same correct bodies as GPT-4.1 on the first call in both conditions, using 59–74 output tokens per call. GPT-4.1 used 12 output tokens across its six calls. [Original easy controls](phase-20d-public-openai.json) · [Higher-cap rerun](phase-20d-public-gpt55-2048.json)

The harder goals tested distance outside an interval, signed rounding to the nearest five, weighted UTF-8 byte lengths, a little-endian buffer header, scoring a nested record and applying a flag-selected transformation twice. At 2,048 tokens, all 18 GPT-4.1 replies finished normally. Its longest reply used 29 tokens, and each repair repeated the rejected body. For example, its header reader supplied an owned buffer to a word requiring a borrow. GPT-5.5 borrowed the buffer for each read and combined bytes 1 and 2 into 513. [Six public goals and oracles](phase-20d-harder-public-plan.json) · [Initial results](phase-20d-harder-public-results.json) · [Cap-matched GPT-4.1 results](phase-20d-harder-gpt41-2048-results.json)

## Why the dispatch case has two scores

The goal asked the model to choose `rise` or `fall` and apply the chosen word twice using an execution token. That token is a value naming a word that `execute` can call later.

| Body | Correct behavior | Requested technique |
| --- | --- | --- |
| GPT-5.5 single attempt: `if rise rise else fall fall then` | Pass | Fail. It calls the words directly. |
| GPT-5.5 repair rerun, both proposals: `if rise else fall then dup >r execute r> execute` | Fail at static checking | Fail. The branch leaves an integer where `execute` needs a token. |
| Frozen reference: `if ' rise else ' fall then dup >r execute r> execute` | Pass | Pass. Quoting selects a token, and the saved copy supplies the second call. |

Requiring the technique changes GPT-5.5's harder single-attempt score from 6/6 to **5/6**. The repair rerun reproduced both rejections offline. The original transport failure remains in the record so a missing response can be distinguished from a model error. [Rerun rubric](phase-20d-gpt55-dispatch-rerun-plan.json) · [Scored proposals](phase-20d-gpt55-dispatch-rerun-results.json) · [Offline learning exercises](../learning/model-profiles.md)

## Budget and formal decision

The approved ceiling was **$5.00**. Reported usage across all public runs amounts to **$0.213332** in estimated fees. The ledger retains **$0.232880** for two dispatches without usage, leaving **$4.553788** available. These figures await invoice reconciliation. The standard rates used per million tokens were $2 input and $8 output for GPT-4.1, and $5 input and $30 output for GPT-5.5, including reasoning tokens as output. Two catalogs supported the pricing check when the provider's pricing page was inaccessible. [Pricing evidence and cumulative ledger](phase-20d-openai-preparation.md#pricing-and-shared-budget)

The formal primary remains `gpt-4.1-2025-04-14`. Formal collection needs 48 fresh restricted goals, independently human-written scoring cases and human review of a known answer and a plausible wrong answer for each goal. It also needs overlap checks, a reviewed budget and disclosure terms, and authorization of the frozen inputs. A go decision requires complete matched evidence and exact replay, with the primary enumeration-plus-model condition solving at least **29/48** and at most **5% of accepted bodies** failing the oracle. The public controls contribute zero observations to that decision. [Formal prerequisites](phase-20d-openai-preparation.md#formal-collection-prerequisites) · [Decision protocol](../tech-direction/synthesis-evaluation.md)
