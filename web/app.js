import "./icons.js";
import {setupEditor, setBuiltins, project, reveal} from "./editor.js";
import {setupCompiler} from "./compiler.js";
import {setupImages} from "./images.js";
import {setupControls} from "./controls.js";
import {connect} from "./engine.js";

const $ = selector => document.querySelector(selector);
const command = $("#command");
const log = $("#log");
const search = $("#search");
const history = [];
let historyIndex = 0;
let draft = "";
let engine;
let waiting = false;
let dictionary = [];

function element(tag, text, style = "") {
  const node = document.createElement(tag);
  node.textContent = text;
  node.className = style;
  return node;
}

function print(text, style) {
  const preview = style !== "output" && text.length > 8000 ? text.slice(0, 8000) + "…" : text;
  log.append(element("pre", preview, style));
  while (log.children.length > 200) log.firstElementChild.remove();
  log.scrollTop = log.scrollHeight;
}

function renderWords() {
  const list = $("#words");
  const filter = search.value.toLowerCase().trim();
  const expanded = new Set([...list.querySelectorAll("details[open] b")].map(b => b.textContent));
  list.replaceChildren();
  for (const {name, effect, detail, user, library, kind} of dictionary) {
    if (!name.toLowerCase().includes(filter)) continue;
    const entry = document.createElement("details");
    entry.open = expanded.has(name);
    const summary = document.createElement("summary");
    summary.append(element("b", name, user ? "user" : ""), element("span", `( ${effect} )`));
    if (["generated", "template", "compiler", "constant", "record", "sequence", "map", "generic"].includes(kind)) {
      summary.append(element("small", kind[0].toUpperCase() + kind.slice(1), "origin"));
    }
    entry.append(summary, element(user || library ? "pre" : "p", detail));
    list.append(entry);
  }
  if (!list.childElementCount) list.append(element("p", "No matching words"));
}

const updateImage = setupImages(({width, height, data}) => {
  if (waiting) return;
  print("Open image", "sent");
  handle(engine.pushImage(width, height, data));
}, message => print(message, "error"));

function renderStorage(rows) {
  const pane = $("#storage");
  pane.replaceChildren();
  if (!rows.length) {
    pane.append(element("p", "No storage in use", "no-storage"));
    return;
  }
  pane.append(element("h3", "Storage"));
  for (const {name, type, value, length, preview} of rows) {
    const row = element("div", "", "slot");
    const size = length === null ? "vacant" : length + (length === 1 ? " byte" : " bytes");
    row.append(element("b", name), element("span", type), element("strong", value ?? size));
    if (preview.length) {
      const suffix = preview.length < length ? " …" : "";
      row.append(element("code", preview.join(" ") + suffix));
    }
    pane.append(row);
  }
}

const controls = setupControls(async data => {
  if (waiting) return;
  let reply = engine.event(data);
  if (reply instanceof Promise) {
    busy(true, true);
    reply = await reply;
    if (!reply) return;
    busy(false);
  }
  handle({...reply, text: reply.error ? reply.text : ""});
}, message => print(message, "error"));

function render(reply, replace = false) {
  if (!reply.error) controls.render(reply.ui, replace);
  const {stack, words, continuing} = reply;
  updateImage(engine, reply);
  $("#depth").textContent = stack.length;
  $("#clear").disabled = !stack.length || continuing;
  $("#prefix").textContent = continuing ? "..." : "❯";
  command.placeholder = continuing ? "Continue input…" : "Enter knotforth code…";
  const list = $("#entries");
  list.replaceChildren();
  $("#sample").disabled = continuing;
  stack.toReversed().forEach(({type, value}, index) => {
    const row = document.createElement("div");
    row.className = "entry";
    row.append(element("span", index || "TOP", "index"), element("span", value, "value"),
      element("span", type, "type " + type));
    list.append(row);
  });
  renderStorage(reply.storage);
  $("#stack").scrollTop = 0;
  dictionary = words;
  $("#total").textContent = words.length;
  renderWords();
}

function handle(reply, replace = false) {
  const showing = !$("#preview").hidden;
  const hadControls = !$("#controls").hidden;
  render(reply, replace);
  const opened = (!showing && !$("#preview").hidden) || (!hadControls && !$("#controls").hidden);
  if (opened && matchMedia("(max-width: 750px)").matches) {
    $(".stack").scrollIntoView({block: "nearest"});
  }
  if (reply.output) print(reply.output, "output");
  if (reply.text) print(reply.text, reply.error ? "error" : "result");
}

function busy(value, handlingEvent = false) {
  waiting = value;
  // A pending event owns a FIFO. Don't accept events against a pending editor Run.
  $("#controls").inert = value && !handlingEvent;
  $("#status").textContent = value ? "Waiting for workers…" : "Wasm ready";
  $("#run").disabled = $("#prompt button").disabled = value;
  command.readOnly = value;
}

async function submit(text) {
  if (!engine || !text.trim()) return;
  if (waiting) {
    if (text.trim().toLowerCase() !== "reset") return;
    engine.cancel();
    busy(false);
  }
  let reply = engine.enter(text);
  if (reply instanceof Promise) {
    busy(true);
    reply = await reply;
    if (!reply) return;
    busy(false);
  }
  if (!reply.error && reply.text === "Session reset") {
    compiler.reset();
    log.replaceChildren();
    command.value = draft = search.value = "";
    history.length = 0;
  } else {
    if (history.at(-1) !== text) history.push(text);
    if (history.length > 100) history.shift();
    print(text, "sent");
  }
  historyIndex = history.length;
  handle(reply, reply.text === "Session reset");
}

async function run() {
  if (!engine || waiting) return;
  const {names, root, libraries, bundle} = project();
  print("Run " + names[0], "sent");
  let reply;
  try {
    reply = bundle ? bundle.play(root, libraries) : engine.play(compiler.resolved ?? root, libraries);
  } catch (error) {
    print(error.message, "error");
    return;
  }
  if (reply instanceof Promise) {
    busy(true);
    reply = await reply;
    if (!reply) return;
    busy(false);
  }
  handle(reply, true);
}

const compiler = setupCompiler(project, reveal, () => engine?.isolated);
setupEditor(run, message => print(message, "error"), compiler.changed, (archive, lock) => {
  if (!engine || waiting) throw Error("Wait for the current operation to finish.");
  return engine.openBundle(archive, lock);
});
$("#compile").onclick = compiler.compile;
$("#test").onclick = compiler.test;
$("#prompt").onsubmit = e => {
  e.preventDefault();
  submit(command.value);
  command.value = draft = "";
  command.focus();
};
command.onkeydown = e => {
  if (!["ArrowUp", "ArrowDown"].includes(e.key)) return;
  e.preventDefault();
  if (historyIndex === history.length) draft = command.value;
  const step = e.key === "ArrowUp" ? -1 : 1;
  historyIndex = Math.max(0, Math.min(history.length, historyIndex + step));
  command.value = history[historyIndex] ?? draft;
  command.setSelectionRange(command.value.length, command.value.length);
};
$(".stack").onclick = event => {
  const button = event.target.closest("[data-word]");
  if (button) submit(button.dataset.word);
};
$("#run").onclick = run;
$("#clear").onclick = () => submit("clear");
$("#reset").onclick = () => submit("reset");
$("#erase").onclick = () => log.replaceChildren();
$("#guide").onclick = () => $("dialog").showModal();
search.oninput = renderWords;
document.addEventListener("keydown", event => {
  if (event.key === "/" && !event.target.matches("textarea, input, select") && !$("dialog").open) {
    event.preventDefault();
    search.focus();
  }
});

try {
  engine = await connect(controls.available);
  window.addEventListener("pagehide", () => {
    compiler.reset();
    controls.detach();
    engine.cancel();
    busy(false);
  });
  window.addEventListener("pageshow", event => {
    if (event.persisted) render(engine.inspect(), true);
  });
  const initial = engine.inspect();
  $("#version").textContent = "v" + initial.version;
  setBuiltins(initial.words);
  render(initial);
  for (const snippet of document.querySelectorAll(".snippets button")) {
    snippet.disabled = false;
    snippet.onclick = () => {
      submit(snippet.textContent);
      command.focus();
    };
  }
  $("#test").disabled = $("#compile").disabled = false;
  command.disabled = $("#prompt button").disabled = $("#run").disabled = $("#reset").disabled = false;
  $("#status").textContent = "Wasm ready";
  $("#status").dataset.state = "ready";
} catch (err) {
  $("#status").textContent = "Wasm unavailable";
  $("#status").dataset.state = "failed";
  print("Unable to start the Wasm engine. " + err.message, "error");
}
