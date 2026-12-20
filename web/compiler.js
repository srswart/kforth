// Each edit invalidates the whole project. Compiling twice without an edit
// still starts two requests, only the last of which may publish a result.
export function setupCompiler(project, reveal, jobs) {
  const panel = document.querySelector("#build");
  let revision = 0;
  let request = 0;
  let current = null;

  function show(state, title, message = "") {
    panel.hidden = false;
    panel.dataset.state = state;
    const heading = document.createElement("strong");
    heading.textContent = title;
    const version = document.createElement("span");
    version.textContent = "Revision " + revision;
    panel.replaceChildren(heading, version);
    panel.scrollTop = 0;
    if (message) {
      const detail = document.createElement("p");
      detail.textContent = message;
      panel.append(detail);
    }
  }

  function discard() {
    request++;
    jobs()?.cancel();
    current = null;
  }

  function reset() {
    discard();
    panel.replaceChildren();
    panel.hidden = true;
    delete panel.dataset.state;
  }

  function changed() {
    revision++;
    if (panel.hidden) return;
    discard();
    show("changed", "Edited · Compile again");
  }

  function report(diagnostic, names) {
    const {message, truncated, stage} = diagnostic;
    const titles = {
      input: "Invalid project", link: "Library error", check: "Check failed",
      emit: "Wasm generation failed", limit: "Size limit exceeded",
    };
    show("error", titles[stage] ?? "Compile failed", message + (truncated ? "…" : ""));
    for (const [key, label] of [["location", ""], ["borrow", "Loan"], ["expansion", "Expansion"]]) {
      const site = diagnostic[key];
      if (!site) continue;
      const link = document.createElement("button");
      link.dataset.site = key;
      const file = names[site.source];
      const duplicate = names.indexOf(file) !== names.lastIndexOf(file);
      const origin = site.source ? "Library " + site.source : "Root";
      const target = [file, site.line, site.column].join(":");
      link.textContent = [label, duplicate && origin, target].filter(Boolean).join(" · ");
      link.onclick = () => reveal(site);
      panel.append(link);
    }
  }

  function button(label, action) {
    const node = document.createElement("button");
    node.textContent = label;
    node.onclick = action;
    panel.append(node);
    return node;
  }

  function actions() {
    for (const word of current.exports) {
      if (word.inputs.length === 0) {
        button("Call " + word.name, () => invoke(word.name)).dataset.export = word.name;
      }
    }
    button("Reset build", reset).id = "reset-build";
  }

  function pending(state, title) {
    show(state, title);
    button("Stop", () => {
      request++;
      jobs().cancel();
      show("stopped", current ? "Call stopped" : "Compile stopped");
      if (current) actions();
    }).id = "stop-build";
    button("Reset build", reset).id = "reset-build";
  }

  function failure(error) {
    const timeout = error.name === "TimeoutError";
    show(timeout ? "timeout" : "error", current ? "Call failed" : "Compile failed", error.message);
    if (current) actions();
  }

  function ready() {
    const exports = current.exports.map(word => word.name).join(", ");
    show("ready", "Compiled · " + current.bytes.length + " bytes", "Exports · " + exports);
    actions();
  }

  function returned(name, value, output) {
    show("called", name + " returned");
    const result = document.createElement("code");
    result.id = "call-value";
    result.textContent = value ?? "void";
    panel.firstElementChild.append(" ", result);
    if (output) {
      const text = document.createElement("pre");
      text.id = "call-output";
      text.setAttribute("aria-label", "Program output");
      text.textContent = output;
      panel.append(text);
    }
    actions();
  }

  async function invoke(name) {
    const attempt = ++request;
    pending("calling", "Calling " + name + "…");
    try {
      const {value, output} = await jobs().invoke(current, name);
      if (attempt !== request) return;
      returned(name, value, output);
    } catch (error) {
      if (attempt === request) failure(error);
    }
  }

  async function compile() {
    const id = ++request;
    const {root, libraries, names} = project();
    current = null;
    pending("pending", "Compiling…");
    try {
      const result = await jobs().compile(root, libraries);
      if (id !== request) return;
      if (result.error) {
        report(result.diagnostic, names);
        return;
      }
      current = {...result, revision};
      ready();
    } catch (error) {
      if (id === request) failure(error);
    }
  }

  return {compile, changed, reset, get current() { return current; }};
}
