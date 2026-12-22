---
advance:
  id: "ADV-WEB-022"
  title: "Deliver the live one-rack bowling notebook"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web"]
  started_at: "2026-12-22T13:13:44.648598+00:00"
  implementation_completed_at: "2026-12-22T13:17:31.334158+00:00"
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Give a newcomer a working stack expression on the opening screen and a downloadable Wasm word by the end of one short lesson. The pilot uses the existing browser interpreter and compiler workers. [Lesson, worked answers and replay](../../../../docs/learning/bowling-notebook.md)

## Behavioral change

Each editable experiment runs with its declared inputs. Editing a shared definition retires dependent results and the previous download. The hosted page and single HTML file execute the same code. The prepared proposal has a weak passing example and a stronger counterexample. Learners can repair it and carry their source into the terminal cockpit.

## Risk and evidence

A stale result beside a changed definition could teach the wrong stack effect. The [offline browser test](../../../../tests/notebook.py) changes the definition to return 42, reruns the tests and export, and verifies both downloaded files. Desktop and narrow layouts received a visual check. A first-time learner walkthrough remains open.

## Check for Understanding

1. In the first cell of `web/notebook.html`, which value is on top before subtraction, and which pair would give a positive result?
2. In `web/notebook.js`, why does changing an example leave a Wasm download usable while changing the definition invalidates it?
3. A shared loan on the return stack makes the last `drop` fail. What would displaying the last successful session stack suggest about execution?
4. In the proposal cell, which two observations distinguish a correctly rejected roll from a rejection that mutated the rack?
5. How does `tests/notebook.py` check that the exported module and downloaded project source reflect the learner’s edits?
