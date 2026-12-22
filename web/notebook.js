import { connect } from "./engine.js";

import { lessons } from "./lessons.js";
import { setupLearningPath } from "./learning-path.js";

const byId = (id) => document.getElementById(id);
const cells = [...document.querySelectorAll("#start article section")];
const runAll = byId("run-all");
let engine;
let revision = 0;
let running = false;

function setResult(cell, state, text) {
  const out = cell.querySelector("output");
  out.dataset.state = state;
  out.textContent = text;
  const ran = cells.filter((node) =>
    ["done", "error"].includes(node.querySelector("output").dataset.state),
  );
  byId("progress").textContent = `${ran.length} of ${cells.length} cells run`;
}

function busy(value) {
  running = value;
  for (const button of document.querySelectorAll("#start .run, #run-all")) {
    button.disabled = value || !engine;
  }
}

function fileLink(link, content, type) {
  if (link.href) URL.revokeObjectURL(link.href);
  link.removeAttribute("href");
  if (content !== null)
    link.href = URL.createObjectURL(new Blob([content], { type }));
}

const definition = () => byId("definition").value;
const setup = "7 variable down";
function reviewTests(full) {
  const invalid = full ? "4 roll down @ -> -2 7" : "4 roll -> -2";
  return `test: review\n  T{ ${invalid} }T\n  T{ 3 roll down @ -> 0 10 }T ;`;
}
function reviewSource(full) {
  return [definition(), setup, byId("candidate").value, reviewTests(full)].join(
    "\n",
  );
}
function updateSource() {
  byId("review-spec").textContent =
    setup + "\n" + reviewTests(byId("observe").checked);
  const project = [
    reviewSource(true),
    byId("assertions").value,
    ": main ( -- i32 ) down @ pins-left ;",
  ].join("\n");
  fileLink(byId("source"), project + "\n", "text/plain");
}

function invalidate(cell, field) {
  ++revision;
  engine?.isolated.cancel();
  const affectsWord = field === byId("definition");
  const affected = affectsWord
    ? [cell, byId("tests"), byId("review"), byId("wasm")]
    : [cell];
  for (const item of cells) {
    const state = item.querySelector("output").dataset.state;
    if (state && (affected.includes(item) || state === "running")) {
      setResult(item, "stale", "Edited · run again");
    }
  }
  if (affected.includes(byId("wasm"))) {
    fileLink(byId("download"), null);
    byId("download").hidden = true;
  }
  updateSource();
}

function checked(reply) {
  if (reply.error)
    throw Error(reply.diagnostic?.message || reply.text || "Check failed");
  return reply;
}

function stack(reply) {
  return "[ " + reply.stack.map((item) => item.value).join("  ") + " ]";
}

async function evaluate(cell, version) {
  setResult(cell, "running", "Running…");
  try {
    let message;
    let state = "done";
    switch (cell.id) {
      case "order": {
        const source = byId("expr").value;
        const operands = /^\s*(-?\d+\s+-?\d+)\s+-\s*$/.exec(source);
        const before = operands
          ? "Before −   " +
            stack(checked(engine.run(operands[1]))) +
            "\nAfter −    "
          : "Stack   ";
        message = before + stack(checked(engine.run(source)));
        break;
      }
      case "word": {
        const reply = checked(
          engine.run(definition() + "\n" + byId("example").value),
        );
        const word = reply.words.find((w) => w.name === "pins-left" && w.user);
        if (!word)
          throw Error("Define pins-left so the following cells can call it.");
        message = `Dictionary   ${word.name}  ${word.effect}\nStack        ${stack(reply)}`;
        break;
      }
      case "tests":
      case "review": {
        const source =
          cell.id === "tests"
            ? definition() + "\n" + byId("assertions").value
            : reviewSource(byId("observe").checked);
        const result = checked(await engine.isolated.compile(source, [], "42"));
        state = result.failures.length ? "error" : "done";
        message = [
          result.summary.trim(),
          ...result.failures.map((f) => f.message),
        ].join("\n");
        break;
      }
      case "loans":
        message = "Stack   " + stack(checked(engine.run(byId("loan").value)));
        break;
      case "wasm": {
        const input = byId("arg");
        if (!input.validity.valid)
          throw Error("Enter a whole number in the signed i32 range.");
        const arg = input.valueAsNumber;
        const source =
          definition() + "\nexport : remaining ( i32 -- i32 ) pins-left ;";
        const program = checked(await engine.isolated.compile(source));
        if (version !== revision) return;
        const result = await engine.isolated.invoke(program, "remaining", [
          arg,
        ]);
        if (version !== revision) return;
        fileLink(byId("download"), program.bytes, "application/wasm");
        byId("download").hidden = false;
        message = `remaining(${arg}) → ${result.value}\n${program.bytes.length} bytes · compiled and called in this browser`;
        break;
      }
    }
    if (version === revision) setResult(cell, state, message);
  } catch (error) {
    if (version === revision) setResult(cell, "error", error.message);
  }
}

async function run(items) {
  if (running || !engine) return;
  const version = revision;
  busy(true);
  try {
    for (const cell of items) {
      if (revision !== version) break;
      await evaluate(cell, version);
    }
  } finally {
    busy(false);
  }
}

for (const cell of cells) {
  cell.querySelector(".run").addEventListener("click", () => run([cell]));
  cell.addEventListener("input", (event) => invalidate(cell, event.target));
  cell.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      run([cell]);
    }
  });
}
runAll.addEventListener("click", () => run(cells));
updateSource();

function highlight() {
  const current =
    cells
      .filter((cell) => cell.getBoundingClientRect().top <= innerHeight * 0.4)
      .at(-1) ?? cells[0];
  for (const link of document.querySelectorAll("#start nav a")) {
    if (link.hash === "#" + current.id)
      link.setAttribute("aria-current", "location");
    else link.removeAttribute("aria-current");
  }
}
window.addEventListener("scroll", highlight, { passive: true });
highlight();

setupLearningPath(lessons, {
  getEngine: () => engine,
  checked,
  stack,
  leaveBowling() {
    ++revision;
    engine?.isolated.cancel();
    for (const cell of cells) {
      if (cell.querySelector("output").dataset.state === "running") {
        setResult(cell, "stale", "Run again");
      }
    }
  },
});

try {
  engine = await connect();
  byId("engine").textContent = "Wasm ready";
  busy(false);
  for (const button of document.querySelectorAll("#course .run")) button.disabled = false;
} catch (error) {
  byId("engine").textContent = "Engine unavailable";
  setResult(
    cells[0],
    "error",
    error.message + ". Open the built notebook or serve target/playground.",
  );
}
