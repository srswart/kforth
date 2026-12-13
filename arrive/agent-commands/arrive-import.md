# ARRIVE Import

Guided catalog → select → map → confirm. The agent judges mapping; persistence
of bindings, topology, and **new** advance files is only through deterministic
CLI verbs (TD-EXTCTX-004, TD-SPLIT-004, TD-AURAMAP-002). WASM `prompt` is not used.
After apply, this command runs a **harness LLM** pass to finish planned
advance bodies — that is not a CLI model call.

## Hard rules

- **Do not** create bindings, systems, components, or **new** advance files
  yourself. The supported writer is `arrive import apply`. Promote persists
  only through `arrive import rebind`.
- **Do not** invent owners, selectors, stages, or invariants. Those stay empty
  for humans after apply.
- **Do not** put tokens, PATs, or API keys in envelopes, catalogs, or logs.
- **Do not** call `arrive import apply --yes` unless the user explicitly asked
  for unattended apply. Default is show the plan, then apply after confirm
  (omit `--yes` so the CLI stays propose-and-confirm).
- System and component **existence is on disk** (`arrive/systems/<id>/` and
  `arrive/systems/<id>/components/*.yaml`), not `registry.systems`.
- **Brief context first.** If the full source brief (or Jira description) is
  not already markdown under `arrive/imports/<binding-id>.md`, fetch and apply
  that source **before** feature/story work. Bootstrapping has no other
  context of what to build.
- **Two passes for a feature.** Apply writes the deterministic stub (title,
  snapshot objective, `external_refs`, `planned`). Then the harness LLM
  fills the remaining advance body from the brief markdown and other repo
  inputs. Do not leave feature advances as title-only stubs.

## Steps

1. **Open bindings** (so this session sees pending source items):

```bash
arrive import list --json
```

Check whether a brief (or Jira epic/issue used as the brief) already has
`arrive/imports/<binding-id>.md` with real body text, not an empty file.

2. **Choose a path** with the user:
   - **Bootstrap / new project** — full brief markdown into import, then
     topology + features
   - **Implement a feature** — brief markdown must already be in import;
     then fetch the feature, apply, agent-enrich
   - **Jira** — fetch one issue or a JQL/board/filter scope (issue
     description is the brief analog)
   - **Promote** — Jira-only work that now has Aura (`haze-id-*`) → rebind,
     not apply

3. **List / fetch via plugin** (install the plugin first if the verb is
   missing: `./scripts/install-dev-plugins.sh` or
   `ARRIVE_PLUGIN_INSECURE=1 arrive plugin add plugins/aura --yes`).

### 3a. Brief markdown (required before feature work)

If `arrive/imports/<provider>__<brief-id>.md` is missing or has no
substantive content:

```bash
arrive aura catalog brief
arrive aura fetch --type business-brief --id <BRIEF_ID> --json > /tmp/brief-envelope.json
# optional: keep the Share-API document in docs/ (plugin does not write files)
# arrive aura fetch --type business-brief --id <BRIEF_ID> --markdown > docs/briefs/<BRIEF_ID>.md
# review snapshot.description_md — it must be the full brief, not a title
arrive import apply --from /tmp/brief-envelope.json
# --create-topology only when the user confirmed inventing a new system
```

Jira analog: `arrive jira fetch --issue <KEY> --json` then apply. Apply
writes `arrive/imports/<binding-id>.yaml` **and**
`arrive/imports/<binding-id>.md` from `snapshot.description_md`.

**Stop** if `description_md` is empty after fetch. Do not invent a brief.
Ask the user to re-fetch, use `--from-export`, or supply the markdown.

Offline Aura: `arrive aura fetch --from-export --business <business.md> --solution <solution.md> --json`.

### 3b. Feature / story catalog and fetch

```bash
arrive aura catalog feature --brief <BRIEF_ID>
arrive aura catalog story --brief <BRIEF_ID>
arrive aura fetch --type feature --id <ID> [--version N] --brief <BRIEF_ID> --json
arrive aura fetch --type story --id <ID> [--version N] --brief <BRIEF_ID> --json
```

Add `--json` on catalog only when the user wants a JSON array. Default
catalog output is a text list.

Jira:

```bash
arrive jira fetch --issue <KEY> --json
arrive jira fetch --jql '<JQL>' --json
arrive jira fetch --jql '<JQL>' --system <id> --component <id> --json
```

Write envelope JSON to a temp file the user can review (no secrets).

4. **Review the proposal** (agent judgment; do not silently “fix” governance):
   - `proposal.mapping`: `business-only` (Aura solution 404) vs `two-halves`
   - `proposal.systems` / `components` / `advances` — titles and `implements` refs
   - Selectors and owners must be empty; `stage` incubating; advances `planned`
   - **Attach vs create:** if the named system/component already exists on disk,
     attach (no `--create-topology`). If the user wants a **new** system or
     component that is not on disk, say so and ask whether to use the
     exceptional `--create-topology`. Do not invent topology without that flag.
   - Existence check: `ls arrive/systems/<id>/system.yaml` and
     `arrive/systems/<id>/components/<id>.yaml` (or `arrive info`).

5. **Confirm** the mapping, flags, and envelope with the user.

6. **Pass 1 — persist through apply** (deterministic stub):

```bash
arrive import apply --from <envelope.json>
# add --create-topology only when the user confirmed inventing topology
# add --yes only when the user asked for unattended apply
```

Confirm `arrive/imports/<binding-id>.md` exists when the snapshot had
markdown (brief, issue description, or feature body).

7. **Pass 2 — harness LLM enrichment** (feature / story implementation only)

Skip this pass when the user only imported a brief for later, or only
wanted topology. Run it when they are **implementing a feature** (or a
story that should become a real advance, not a title stub).

For each **apply-created** planned advance id from the apply result:

1. Read, do not recreate, the advance file apply wrote.
2. Keep frontmatter identity: `id`, `system`, `primary_component`,
   `components`, `status: planned`, `external_refs`. Do not add owners,
   selectors, or `model_usage`.
3. Construct the remaining body with this session's model, using:
   - `arrive/imports/<brief-binding>.md` (full brief)
   - this feature/story envelope snapshot and pins
   - `docs/tech-direction/` when present
   - `arrive/implementation-plan.yaml` and `.arrive/work-context.json`
   - sibling advances and `system.yaml` / component YAML **on disk**
   - `arrive-advance-writing` (Objective, Behavioral Change, Risk +
     Rollback, Evidence, Check for Understanding)
4. Planned work: write what the change **will** do, not fake
   `## Changes Made` or `implementation_completed_at`.
5. Same-system `components` only. Name other systems in prose.

Do not open new advance files. Do not change status to `in_progress` or
`complete` in this pass.

8. **Promote** (Aura adopted after a Jira-only import) — not apply:

```bash
arrive aura promote --binding <id> --jira-key <KEY> --type <type> --id <id> --version N --json
# after the user confirms the printed rebind request:
arrive import rebind --from <rebind.json> --yes
```

## After apply

Remind the user that humans still own selectors, owners, stages, and
invariants. Re-run `arrive import list --json` to show the new binding.
Point at `arrive/imports/<binding-id>.md` when the brief was imported.
Do not generate or hand-edit `.cursor/rules/arrive-imports.mdc` in this
command; listing bindings with the CLI is the supported awareness path.

## Expected output

Summarize: provider, object id, whether brief markdown was already present
or fetched, `proposal.mapping`, attach vs `--create-topology`, apply/rebind
command that was run (or the dry-run plan), binding id, path of
`arrive/imports/<id>.md`, generated advance ids, and whether the harness
pass filled their bodies.
