---
advance:
  id: "ADV-CORE-012"
  title: "Integrate locked projects into the CLI and terminal"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "packages", "repl"]
  started_at: "2026-12-19T13:10:00Z"
  implementation_completed_at: 2026-12-20T14:52:07Z
  review_time_estimate_minutes: 156
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 85
  risk_flags: [public_api]
  evidence: ["tidy:preparatory", "tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/packages.md#locked-projects-in-the-cli) · Follows [ADV-PACKAGES-003](ADV-PACKAGES-003.md)

Let learners create, inspect, update and use a local project with one dependency model across commands.

## Behavioral Change

The same manifest supplies libraries to check, build and the terminal REPL. Existing single-file and explicit-library commands remain usable.

The project commands are `project init DIR CALLER`, `project add DIR [--dependency] MANIFEST...`, `project lock DIR`, `project update DIR`, `project inspect DIR` and `project bundle DIR OUT`. Select `--project DIR` or `--bundle FILE --lock LOCK` for check, build or repl. Read the existing lock for every consumer. A project REPL starts with the caller's definitions and an empty stack. Test the tempting shortcut of attaching all locked files directly and then importing Base from a later prompt.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Specify proposed project selection, add, lock, inspect and bundle workflows. Define precedence or reject ambiguous combinations with `--lib`. Update the installer and help as needed.
- [x] Route project sources through the same `src/driver` and session assembly paths. Demonstrate updating a dependency in one consumer while the other remains pinned.

## Bug Fixes

The raw library route allows an import from any attached module. Reusing just those files would expose transitive modules in later project submissions. The project terminal now checks each new import against the original resolution. The explicit library route keeps its existing behavior.

## Risk + Rollback

Selection is explicit. Reject mixed project, bundle, file and library inputs before reading them. Treat local project paths as trusted configuration and obtain a bundle lock independently. Review caller code separately. Opening the terminal leaves `main` uncalled. Only a completely loaded replacement can discard the active session. A failed build prints no artifact path.

To roll back, withdraw the project selectors, management commands and terminal integration together. Keep the existing package and bundle APIs and the single-file and `--lib` routes. Neither lock nor bundle format changed.

## Evidence

- [x] All 277 previous tests passed after the separate tidy commit. The first five CLI cases failed on `project init` before implementation. All six [project tests](../../../../tests/projects.rs) now pass, including a caller with a trapping main and an invalid top-level expression.
- [x] [Locked host checks](../../../../tests/hosts.py) built both consumers on native, WASI, Rust Wasm and direct Wasm. Native and WASI printed 20 and 4. Chromium called each Wasm export twice on each of two instances with the same answers. The terminal reproduced both. A project-specific update changed Combined to 32. Difference stayed at 4 until its own update produced −8.
- [x] Changing Base made an existing direct build fail without printing or touching the previous artifact. The lock bytes stayed identical. Failed reload preserved 7 on the stack and the earlier Combined word. In a separate trial an invalid caller passed dependency inspection, failed reload and left a prompt-defined word available.
- [x] Ran the [lesson](../../../../docs/learning/phase-19.md#96--which-project-changed) and checked [T54 through W54](../../../../docs/learning/checks.md#locked-terminal-projects), including the controls for direct Base access, `clear`, mixed attachments and a wrong external lock. A fresh offline installation ran the bundled caller with an empty PATH.

## CI Evidence Notes

Local verification through `7f99e1d` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings` and `cargo test --workspace --locked --no-fail-fast` (283). Release builds, the web engine build, `wasm32-wasip1` library check, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4) and offline `dist/package.py` passed. Ran the eight new `tests/hosts.py` project cases directly, plus `python3 tests/browser.py` (144 offline checks with emulated touch). No hosted run for this advance.

## Changes Made

The combined API, driver, multi-host tests and course material score above 60. Review the following groups separately. Project edits use the existing single-writer publication mechanism. Coordinate simultaneous edits externally.

1. `54c9373` opened the advance. `aa70a78` separated [driver completion](../../../../src/driver/mod.rs) and [import checks](../../../../src/packages/resolution.rs) from input selection. `70cd192` specified the workflows and rollback.
2. `4fb4966` added the [project file](../../../../src/packages/project.rs), [CLI](../../../../src/driver/project.rs) and [terminal reload](../../../../src/driver/terminal.rs). The [session](../../../../src/repl/mod.rs) keeps module visibility for later input.
3. `de3b2a5` and `c45c4b9` shipped the [project example](../../../../examples/library/kforth.project), exercised the installer and checked host execution, output separation and startup.
4. `928cb2b`, `b2d2e0c` and `7f99e1d` documented the commands, lesson and [five CFUNotes](../../../evidence/ADV-CORE-012.json). [ADV-WEB-019](ADV-WEB-019.md) remains planned.

## Check for Understanding

1. In [Lesson 96](../../../../docs/learning/phase-19.md#96--which-project-changed), trace `4 difference` before and after updating only Combined. What would reversing the two scale calls do to the result?
2. Why would the three raw library attachments allow `use: Base`? Follow the [session](../../../../src/repl/mod.rs) from initial loading through a later inline module that tries the same import.
3. Add Double 1.1.0 to both [project catalogs](../../../../src/packages/project.rs) but update just one. Which project should fail if that release has a broken module header? What changes if its manifest fails to parse?
4. A [reload](../../../../src/driver/terminal.rs) fails even though `project inspect` just succeeded. What could have changed outside the lock? How would you prove that a live stack and prompt definitions survived?
5. Two project directories name the same caller and pin different versions. Which path does the [driver](../../../../src/driver/project.rs) use to separate builds? Why should a test run both artifacts after both builds finish?
6. Which paths in the [example](../../../../examples/library/kforth.project) resolve relative to the project? How would you move it as a bundle, verify its dependencies elsewhere and decide whether to run its caller?
