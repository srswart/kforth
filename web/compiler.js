// Each edit invalidates the whole project. Compiling twice without an edit
// still starts two requests, only the last of which may publish a result.
export function setupCompiler(project, reveal, build) {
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
    if (message) {
      const detail = document.createElement("p");
      detail.textContent = message;
      panel.append(detail);
    }
  }

  function reset() {
    request++;
    current = null;
    panel.replaceChildren();
    panel.hidden = true;
    delete panel.dataset.state;
  }

  function changed() {
    revision++;
    const visible = !panel.hidden;
    reset();
    if (visible) show("changed", "Edited · Compile again");
  }

  function report(diagnostic, names) {
    const {message, truncated, stage} = diagnostic;
    show("error", "Compile failed · " + stage, message + (truncated ? "…" : ""));
    for (const [key, label] of [["location", ""], ["borrow", "Loan"], ["expansion", "Expansion"]]) {
      const site = diagnostic[key];
      if (!site) continue;
      const link = document.createElement("button");
      link.dataset.site = key;
      const target = [names[site.source], site.line, site.column].join(":");
      link.textContent = label ? label + " · " + target : target;
      link.onclick = () => reveal(site);
      panel.append(link);
    }
  }

  async function compile() {
    const id = ++request;
    const {root, libraries, names} = project();
    current = null;
    show("pending", "Compiling…");
    // Give the browser a paint before entering the synchronous Wasm compiler.
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    if (id !== request) return;
    try {
      const result = await build(root, libraries);
      if (id !== request) return;
      if (result.error) {
        report(result.diagnostic, names);
        return;
      }
      current = {...result, revision};
      const exports = result.exports.map(word => word.name).join(", ");
      show("ready", "Compiled · " + result.bytes.length + " bytes", "Exports · " + exports);
    } catch (error) {
      if (id === request) show("error", "Compile failed", error.message);
    }
  }

  return {compile, changed, reset, get current() { return current; }};
}
