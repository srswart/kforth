# Tests, invariants and word synthesis

**Phases 20A–20C implemented. Phase 20D has native model proposals and a local pilot. Phase 20E is on hold.** See the [pilot decision](../evaluations/phase-20d.md). See the [current goal syntax and limits](prototype-contract.md#goal-words) and [offline verification results](../evaluations/phase-20c.md). See the [test verification report](../evaluations/phase-20a.md). A programmer should be able to test an ordinary word, add a contract and search for counterexamples without ever generating code. A goal adds one question. Can a bounded search find a body that passes those same checks?

This review translates Shawn Swart’s *kforth design: tests, invariants and AI word synthesis* (20 December 2026) to the tree at `884d013`. The current implementation also supports [contracts and laws](prototype-contract.md#contracts-and-laws). For running code see the [five experiments](../learning/roadmap-20a-20e.md). [Roadmap and advances](../roadmap.md#phase-20a) · [Evaluation protocol](synthesis-evaluation.md) · [Current language](prototype-contract.md)

| Design phase | Scheduled phase | Observable exit |
| --- | --- | --- |
| 21 · Tests | [20A](../roadmap.md#phase-20a) | One file, five runner choices. A mismatch names its span and both stacks. Success and failure preserve state. |
| 22 · Contracts and laws | [20B](../roadmap.md#phase-20b) | Impure clauses fail statically. A bad guarantee traps on each path. A printed seed reproduces a shrunk case. |
| 23 · Goals and offline solve | [20C](../roadmap.md#phase-20c) | Two clean machines resolve the same goal offline. Editing an example reopens it. Ordinary builds revalidate without a proposer. |
| 24 · Model and evaluation | [20D](../roadmap.md#phase-20d) | Replay all four conditions offline, including every false acceptance, then record a go or hold decision. |
| 25 · Host integration | [20E](../roadmap.md#phase-20e) | Only on go, demonstrate a checked response, cache reuse and refusal of an untrusted delivery. |
| Existing roadmap | [21](../roadmap.md#phase-21) | Keep small-model training separate. Complete 20E or explicitly defer it after a hold. Keep evaluation material out of training. |

## What changed since the proposal

- [Phase 16](../evaluations/phase-16.md) closed ADV-HOSTS-011 and [ADV-HOSTS-012](../evaluations/phase-16-performance.md). Rust remains the reference for native, WASI and `wasm`. The [playground](../evaluations/phase-17.md) already compiles with `wasm-direct`. Five calls hit direct-only limits and four later reads differ in the frozen comparison. A result outside the shared envelope is **inconclusive** and cannot approve a body. Keep the case and classify the cause. Never silently switch compilers.
- [Numeric](../../stdlib/numeric.kf) already exports `clamp` for bounds in either order. Its ordered helper is private. Use `limit` below and narrow its vocabulary so search cannot just delegate to the answer. The [checker](../../src/checker/mod.rs) supports ordinary words with at most one result. Only assertions compare arbitrary integer stacks.
- [Package locks](packages.md) use canonical UTF-8 lines and SHA-256 today. [Zed](zed.md) already connects to the language server. Extend those mechanisms. Preserve the stable system ID `081-freecast-core`.
- [Phase 14A](../evaluations/phase-14a.md) separated checker success from task success. Even identical behavior on both backends can be wrong. Only an independent, unseen oracle measures that failure.

## Component boundaries

Keep one compiler system. Add only `synth`. The [implementation plan](../../arrive/implementation-plan.yaml) names the dependencies and the [roadmap](../roadmap.md#phase-20a) links the corresponding acceptance checks.

| Owner | Input and output | Boundary to test |
| --- | --- | --- |
| `syntax` → `checker` | Source → spanned declarations → typed private clauses and assertion instructions | Parsing and checking stay in memory. No proposer or lock reader. |
| `runtime` and `backend` | Shared case descriptions and checked instructions → observable stacks, traps and locations | Interpreter and compiled harnesses get the same inputs. No state survives a test. |
| `packages` and `core` | Bounded files and project settings → independently verified dependency and solution records | Only explicit updates write. Package resolution does not select candidate code. |
| `synth` | Goal, policy, seed and visible words → candidate attempts → gate evidence and selected body | A proposer cannot write the lock or approve its answer. |
| `repl`, `web` and `tooling` | Revision plus explicit action → provisional results, diagnostics or a committed definition | No network on browser or editor paths. No publication after an edit or cancellation. |
| `hosts` | Fixtures, independent answers and frozen runs → parity and decision reports | Keep oracle data outside search and acceptance. Verify both positive and negative controls. |

## 20A · Tests

```forth
: square ( i32 -- i32 ) dup * ;
test: squares
    T{ 7 square -> 49 }T
    T{ -3 square -> 9 }T
    T{ 1 0 / -> trap }T
    T{ "hé" string & len nip -> 3 }T ;
```

A named `test:` has effect `( -- )`. Its assertions are private to the runner. Parse balanced delimiters with spans. Prompt input may continue, file EOF must diagnose. Check both expressions from empty data and return stacks. Require equal arity, only `i32` results and no outstanding loans or return items. A lone `trap` on the right has no result shape. The left must still type-check and finish ownership checks. The checker lowers each assertion to `Assert` or `ExpectTrap` in a separate test plan. Compare bottom to top and report name, file, span, expected and actual values or failure class.

Start each side at the same baseline and discard both outcomes after observation, including successful writes, output and tentative UI changes. Join or cancel scoped work before restoring state. A failure evaluating the expected expression is a test error. An expected runtime trap may include explicit budget exhaustion in standalone tests. A parser error, checker rejection, failed harness launch or external timeout never satisfies `trap`. In synthesis, budget exhaustion always rejects and contract failure can never count as a successful trap.

| Command | Execution path |
| --- | --- |
| `kforth test file.kf` | Interpreter |
| `kforth test file.kf --target native` | Rust executable |
| `kforth test file.kf --target wasi` | Rust plus WASI runner |
| `kforth test file.kf --target wasm` | Rust-generated module |
| `kforth test file.kf --target wasm-direct` | Direct module |

Compiled harnesses run each side in a fresh process. The native and WASI binaries take a probe number. Node instantiates each Wasm module and calls its private test harness exports. Bound runs and preserve both stacks in failure reports. Missing tools fail explicitly. Normal builds omit test exports, laws and unused helpers. These five runner choices differ from the project's five user surfaces. Also check terminal and browser sessions for continuation, cancellation and rollback.

## 20B · Contracts and laws

The [implementation report](../evaluations/phase-20b.md) records the checked controls and replay procedure. Private quotations are inlined between `ContractStart` and `ContractCheck` with fresh slot IDs. The debugger suspends the outer stack. This keeps the caller’s budget and word indices stable. The [language reference](prototype-contract.md#contracts-and-laws) specifies the generator and limits.

```forth
: limit ( v i32 lo i32 hi i32 -- r i32 )
    requires{ lo hi <= }
    ensures{ lo r <= r hi <= and v lo >= v hi <= and 0= r v = or and }
    >r max r> min ;

law: inside ( v i32 lo i32 hi i32 -- i32 )
    assume{ lo hi <= }
    v lo hi limit dup lo >= swap hi <= and ;
```

The proposal’s range-only guarantee leaves `v` unused. The extra condition says an in-range input must come back unchanged. This also satisfies the name-use rule.

Use the [capture parser](../../src/syntax/mod.rs) as precedent for typed slots. Resolve names ignoring ASCII case, reject duplicates, shadowing and unused names, and keep ordinary signatures valid. Read slots only in clauses and law expressions. Ordinary bodies stay point-free. The law uses a generated input frame and starts its expression with an empty data stack. Each clause and law produces exactly one `i32` flag. Zero means false.

| Scope | Values available | When false |
| --- | --- | --- |
| `requires{ }` | Entry integers and temporary shared loans of input owners | Fail at the call before body effects |
| `ensures{ }` | Saved entry integers and result, borrowing an owned result briefly | Fail before publishing the result |
| `assume{ }` | Generated input slots | Discard this draw |
| Law expression | Applicable generated inputs | Reproduce and shrink the failure |

Lower clauses to private checked quotations and `ContractCheck` instructions. Reuse [token flow](../../src/checker/workers.rs) with a stricter purity policy and the [staging](../../src/checker/stage.rs) approach to allowed operations. Follow transitive calls and all possible token targets. Reject unknown effects, mutable state access, writes, output, task/channel operations, UI and unreviewed effects. End loans before resuming the caller. Never keep an owned input alive to run a postcondition. Report the clause and call spans. Interpreter, tests and acceptance always check contracts. Release builds offer `--contracts=trap` and `--contracts=off`, default off, including exports pending review. Check clauses statically in both modes.

Run **256 draws** per law by default under a versioned generator and printed `--seed`. Order signed extrema, −1, 0, 1, powers of two and representable neighbors before pseudorandom draws. Vary coordinates without constructing a Cartesian product. Reserve room for seeded draws. Begin with `i32` and finite records of integers. Defer strings and buffers to a separately measured extension. Count attempts, discards and applicable cases. Over 90% discarded is vacuous and cannot support acceptance. Zero applicable cases always fail. Shrink one coordinate or field at a time toward zero, retaining only applicable cases that reproduce the same failure. Bound shrinking and save both original and reduced tuples.

## 20C · Goals and offline verification

The [working sample](../../examples/goal.kf) replaces the previous definition in a separate file. Keep the law after the goal.

```forth
goal: limit ( v i32 lo i32 hi i32 -- r i32 )
    "Limit v to the ordered interval"
    using: >r max r> min
    requires{ lo hi <= }
    ensures{ lo r <= r hi <= and v lo >= v hi <= and 0= r v = or and }
    T{ 5 0 10 limit -> 5 }T
    T{ -3 0 10 limit -> 0 }T
    T{ 99 0 10 limit -> 10 }T ;
```

The optional intent string is commentary. The `using:` list ends at the next clause, option, assertion or terminator. Resolve names at the declaration, freeze earlier definitions, imported public words, standard vocabulary and reviewed bindings, then narrow that set. Check generated and hand-written definitions through the same entry point. Forbid definitions, imports, staging, `make`, compiler words, recursion and other goals, including indirect escapes through helpers or token dispatch. Reject unresolved targets. Literals, permitted stack operations and balanced branches are possible. Default to 24 word tokens, loops disabled unless the goal says `loops: allow`. Count operators and control markers and bound literal bytes and nesting separately.

Link laws by resolved goal identity, including later laws. Diagnose ambiguous or cyclic associations. The goal has a signature for checking its specification while open. Only a verified body becomes an ordinary definition with a source and lock origin. Generate no special runtime goal instruction. Refuse a signature alone, warn on fewer than three examples without laws and report zero withheld cases explicitly.

### The acceptance gate

Run cheap checks first and stop on the first failure. Split off `floor(example_count / 3)` by a fixed, recorded seed before any request. Use the same split across attempts, backends and replay. Shown examples guide search. Withheld examples influence acceptance only. Human oracle cases belong exclusively to evaluation.

| Stage | Required observation |
| --- | --- |
| 1 · Shape | Exactly one permitted, bounded body in the frozen scope |
| 2 · Check | Matching effect, ownership, loans, return stack and reachable capabilities under the ordinary checker |
| 3 · Examples | Shown assertions match under the interpreter and work budgets |
| 4 · Contracts | Entry and exit checks hold for each applicable call, including generated and withheld cases when run |
| 5 · Laws | Every linked law passes on its recorded draws and is nonvacuous |
| 6 · Withheld | Unshown examples also pass with contracts enabled |
| 7 · Agreement | Every example produces the same ordered integers or classified trap in the interpreter and direct Wasm |

The order assigns blame. Contract instrumentation stays active throughout execution. Never replay a case with contracts disabled just to satisfy an earlier stage. Start each case from a clean snapshot. Apply the interpreter's 100,000 instruction and 4 MiB text budgets and existing resource limits, plus external bounds for compilation, total work and cancellation. Treat unsupported execution or a known host limit as inconclusive. Unexpected disagreement blocks acceptance and produces a regression fixture. Equality between two wrong answers cannot rescue a failed assertion.

The `Proposer` interface maps a bounded request to body texts or a classified error. The following design sketch uses named types. The [internal implementation](../../src/synth/propose.rs) uses strings and supports enumeration and deterministic replay. No model transport ships in this phase.

```rust
pub trait Proposer {
    fn propose(&mut self, request: &Request) -> Result<Vec<Candidate>, ProposeError>;
}
```

A `Candidate` contains body text only. Enumerate shortest first through six words by stack effect and stable vocabulary order. Restrict observational pruning to equivalent typed, pure states on **shown** cases, including both stacks. Sample agreement does not imply equivalence. Preserve alternatives where resources, ownership or state make merging unsafe. Document incompleteness and bound the frontier. Replay uses recorded bodies without a model. Count every candidate against a declared search budget and record deterministic tie order. Among all passing attempts choose the shortest, then earliest. At most eight proposer rounds per goal by default. A round may return a bounded batch. Report rounds, candidate counts and HTTP calls separately.

### Persistence and interfaces

- `kforth solve file.kf [--goal name] [--offline]` is explicit. Only this search path may update `kforth.solve.lock`. Show the body diff before reporting success. No mutation on failure, interruption or changed source. A terminal `solve limit` commits only to the session after full validation. `goals` lists state, proposer and attempts. `see limit` shows the accepted body and origin.
- Use distinct versioned headers with Phase 19's canonical lines, SHA-256, bounded reads and atomic publication. Sort by module-qualified name. Encode variable-length fields unambiguously. Hash a canonical signature, clauses, examples, associated laws, generator/split policy, vocabulary restrictions and body limits. Fingerprint resolved permitted names and effects separately. Record body source and hash, proposer, model if used, prompt digest, attempts, seeds, date, passed counts and format/policy versions. Exclude timestamps from semantic identity.
- Missing or changed specification means **open**. A vocabulary change rechecks the saved candidate first. Even unchanged effects can mask different behavior. Always run the complete gate on locked bodies offline for `check`, `build` and `test`, regardless of release emission settings. Invalid bodies reopen with a named diagnostic and a solve hint. Verification cannot mutate either lock. Combine both checks on the existing project inspection path and retain dependency-only compatibility. Explicitly support or reject goal-bearing bundles at their trust boundary.
- Keep syntax and checker in memory. The [new synth component](../../arrive/systems/081-freecast-core/components/synth.yaml) owns requests, search, verification and evidence. The driver owns file access, settings and command dispatch. Compile transport only for the native solve path. The browser may display test and law results and enumerate locally in a cancellable worker. Zed follows compiler diagnostics and explicitly run results by revision. Typing never launches a search, test suite or HTTP request.

## 20D · Model requests and evaluation

The [native implementation](../development.md#try-a-model-proposal) supports explicit fallback. The [pilot](../evaluations/phase-20d.md) uses separate local conditions.

Try enumeration first. Only an explicitly enabled native solve can proceed to configured HTTP. Require trust in the endpoint before reading a secret or transmitting source. Never let an untrusted checkout redirect credentials. Accept OpenAI-compatible chat and Anthropic Messages adapters. `kforth.solve.toml` names the endpoint, model and environment variable. Never persist the key. Offline mode admits only enumeration and replay. Limit requests, response bytes, tokens, elapsed time and attempts independently.

Construct requests from a short [primer](../../tests/evaluation/primer.json), signature, intent, allowed effects and help from the dictionary, public clauses, laws and shown examples. Ask for one body line. Include the prior candidate and first safe diagnostic on repair. Remove withheld input data, expected values, locations, source excerpts and secret material from feedback and logs. A hidden failure may reveal only its stage. Never send a project file. Treat every response as untrusted. See the [frozen comparison proposal](synthesis-evaluation.md) for oracle isolation and the decision required before 20E.

## 20E · Conditional host integration

The ARRIVE dependency records completion of ADV-HOSTS-019. The report must also explicitly authorize proceeding. A completed report with a hold defers all four 20E advances. A coordinator can submit bounded, versioned JSON to `kforth solve --json`. Return a checked body with its qualified name, specification and body hashes, verification context and provenance, or a structured error. Keep protocol output separate from logs. A content-addressed cache locates candidates by specification and body digest. Revalidate under the current vocabulary and policy on every capable host. Share only by explicit export. A cache hit can avoid search, never confer trust.

Treat delivery to a device unable to replay the gate as a separate trust decision. Before enabling that route, review a signed envelope binding both hashes, vocabulary, target, policy version and validity window. Use an established signing library with external key custody and pinned trust. Reject wrong context, expired or revoked credentials, and unsigned or altered content. No embedded key or model in compiled words. Defer device delivery if trust provisioning remains unresolved.

## Decisions to revisit

These defaults let each advance start with a concrete negative control. Review them before stabilizing syntax or freezing data.

| Question from the proposal | Starting position and reason |
| --- | --- |
| Names in assertions? | Only clauses and laws. Each assertion should be reproducible from an empty stack. |
| Equality for owners? | Reduce explicitly to integers. No implicit clone or equality protocol. |
| Export contract default? | Off for release as proposed. Exercise both modes and revisit exported boundaries separately. |
| Inline rewrite? | Defer `--inline`. Keep source and provenance reviewable independently. |
| Which laws attach? | Static resolved references. Refuse ambiguous associations rather than guessing by spelling. |
| Which examples stay private? | One third rounded down with a recorded stable split. Never redraw on repair. |
| Pruning data? | Shown examples only. Hidden values must not steer generation. |
| First hosted provider? | Test both formats with local fixtures. Freeze a specific hosted model, cost and data policy before any live trial. |
| Where is the log? | Keep sensitive evidence in restricted trial storage. Track sanitized manifests under `arrive/evidence/` and reports in `docs/evaluations/`. Keep logs out of both locks. |

Reserve `T{`, `}T`, `->`, `trap`, `test:`, `requires{`, `ensures{`, `assume{`, `law:`, `goal:`, `using:` and the omitted `loops:` as their forms arrive. Test each spelling in a definition and mixed case. [Today's name rule](../../src/syntax/mod.rs) already excludes colons. Distinguish new incompatibilities from existing rejection. Preserve ordinary fragments, comments and quotations. Check prompt commands against existing definitions before changing dispatch.

For every phase, retain a public worked trace, counterexample, executable exercise and separate answer. Run portable examples across host surfaces and both Wasm routes. Keep new practice cases and all model training data disjoint from the evaluation set. Sampled laws, backend parity and a signature each answer different questions. None proves a program correct.

## Evidence review before implementation

The original 40 records contain 38 implementation advances, one data enablement advance and one evaluation. No record has investigation mode. Separate a conformance check with a known answer from a decision that needs new evidence.

| Phase | Evidence needed before proceeding |
| --- | --- |
| 20A | No separate investigation is needed. ADV-HOSTS-014 has a known oracle. Compare isolated probes on five runners, including the difference between a guest trap and an unavailable or failed runner. |
| 20B | ADV-HOSTS-015 covers contract and law conformance. Keep the documented release default. A change to the exported default would warrant a separate compatibility investigation measuring existing callers and trap behavior. |
| 20C | Before enabling observational pruning in ADV-SYNTH-004, compare against exhaustive search on small vocabularies. Keep unsafe merges disabled. A broader claim about completeness or practicality on the full library needs a dedicated search investigation. |
| 20D | ADV-HOSTS-017 prepares the data, ADV-HOSTS-018 verifies the scorer and ADV-HOSTS-019 is the required quality and performance evaluation. Record a security review of the outbound request boundary before any live trial. |
| 20E | A positive 20D result answers the quality question only. A separate trust investigation is warranted before enabling delivery to non-verifying devices. Establish the receiver’s trust roots, freshness, revocation and offline failure policy before ADV-SYNTH-007. Keep that route disabled without evidence. |

These are decision points for the later phases. Their implementation and any new investigation records remain outside 20A and 20B.
