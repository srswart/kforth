// Each edit invalidates the whole project. Compiling twice without an edit
// still starts two requests, only the last of which may publish a result.
export function setupCompiler(project, reveal, jobs) {
  const panel = document.querySelector("#build");
  let revision = 0;
  let request = 0;
  let current = null;
  let form = null;
  let downloadURL = null;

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

  function revokeDownload() {
    if (downloadURL) URL.revokeObjectURL(downloadURL);
    downloadURL = null;
  }

  function download() {
    revokeDownload();
    const link = document.createElement("a");
    link.download = current.filename;
    const blob = new Blob([current.bytes], {type: "application/wasm"});
    const url = URL.createObjectURL(blob);
    link.href = downloadURL = url;
    link.click();
    setTimeout(() => {
      if (downloadURL === url) revokeDownload();
    }, 1000);
  }

  function releaseBuild() {
    revokeDownload();
    form = null;
    current = null;
  }

  function discard() {
    request++;
    jobs()?.cancel();
    releaseBuild();
  }

  function reset() {
    discard();
    panel.replaceChildren();
    panel.hidden = true;
    delete panel.dataset.state;
  }

  function changed() {
    invalidateSolution();
    revision++;
    discard();
    if (panel.hidden) return;
    show("changed", "Edited · Compile again");
  }

  function report(diagnostic, names) {
    const {message, truncated, stage} = diagnostic;
    const titles = {
      input: "Invalid project", link: "Library error", check: "Check failed",
      solve: "Goal still open", test: "Test failed", emit: "Wasm generation failed", limit: "Size limit exceeded",
    };
    show("error", titles[stage] ?? "Compile failed", message + (truncated ? "…" : ""));
    sites(diagnostic, names);
  }

  function sites(diagnostic, names) {
    for (const [key, label] of [["location", ""], ["call", "Call"], ["borrow", "Loan"], ["expansion", "Expansion"]]) {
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
    node.onclick = () => {
      if (panel.contains(node)) action();
    };
    panel.append(node);
    return node;
  }

  function actions() {
    if (form) {
      panel.append(form);
    } else {
      for (const word of current.exports) {
        button("Call " + word.name, () => invoke(word.name, [])).dataset.export = word.name;
      }
    }
    button("Download Wasm", download).id = "download-wasm";
    button("Reset build", reset).id = "reset-build";
  }

  function clearResult() {
    if (panel.dataset.state === "ready") return;
    panel.dataset.state = "ready";
    panel.querySelector("strong").textContent = buildTitle();
    panel.querySelector(".program-output, p")?.remove();
  }

  function pending(state, title) {
    show(state, title);
    button("Stop", () => {
      request++;
      jobs().cancel();
      show("stopped", state === "solving" ? "Solve stopped" : state === "testing" ? "Tests stopped" : current ? "Call stopped" : "Compile stopped");
      if (current) actions();
    }).id = "stop-build";
    button("Reset build", reset).id = "reset-build";
  }

  function failure(error) {
    const timeout = error.name === "TimeoutError";
    show(timeout ? "timeout" : "error", current ? "Call failed" : "Compile failed", error.message);
    if (current) actions();
  }

  function buildTitle() {
    return "Compiled · " + current.bytes.length + " bytes";
  }

  function ready() {
    if (current.exports.length > 3 || current.exports.some(word => word.inputs.length)) {
      form = exportForm(current.exports, invoke, clearResult);
    }
    show("ready", buildTitle());
    actions();
  }

  function returned(name, value, output) {
    show("called", name + " returned");
    const result = document.createElement("code");
    result.id = "call-value";
    result.textContent = value ?? "void";
    panel.firstElementChild.append(" ", result);
    if (output) {
      const group = document.createElement("div");
      group.className = "program-output";
      const text = document.createElement("pre");
      text.id = "call-output";
      text.setAttribute("aria-label", "Program output");
      text.textContent = output;
      group.append("Output", text);
      panel.append(group);
    }
    actions();
  }

  async function invoke(name, args) {
    const attempt = ++request;
    pending("calling", "Calling " + name + "…");
    try {
      const {value, output} = await jobs().invoke(current, name, args);
      if (attempt !== request) return;
      returned(name, value, output);
    } catch (error) {
      if (attempt === request) failure(error);
    }
  }

  async function compile() {
    const id = ++request;
    releaseBuild();
    const {root, libraries, names, bundle} = project();
    pending("pending", "Compiling…");
    try {
      bundle?.check(root, libraries);
      const result = await jobs().compile(root, libraries, undefined, solution?.lock);
      if (id !== request) return;
      if (result.error) {
        report(result.diagnostic, names);
        return;
      }
      const stem = names[0].replace(/\.kf$/i, "") || "main";
      current = {...result, revision, filename: stem + ".wasm"};
      ready();
    } catch (error) {
      if (id === request) failure(error);
    }
  }

  const tools = document.querySelector("#solve-tools");
  const save = document.querySelector("#export-solution");
  const picker = document.querySelector("#solution-file");
  let solution = null;

  function invalidateSolution() {
    solution = null;
    save.disabled = true;
    const {root, bundle} = project();
    tools.hidden = !!bundle || !/\bgoal:/i.test(root);
  }

  async function solve(file) {
    const id = ++request;
    jobs()?.cancel();
    const {root, libraries, names, bundle} = project();
    if (bundle) return;
    pending("solving", file ? "Verifying lock…" : "Solving offline…");
    try {
      if (file?.size > 65536) throw Error("Solution lock exceeds 64 KiB");
      const lock = file ? new TextDecoder("utf-8", {fatal: true}).decode(await file.arrayBuffer()) : null;
      if (id !== request) return;
      const result = await jobs().compile(root, libraries, "solve", lock);
      if (id !== request) return;
      if (result.error) {
        report(result.diagnostic, names);
        if (current) actions();
        return;
      }
      releaseBuild();
      solution = result;
      save.disabled = false;
      show("solved", file ? "Lock verified" : "Solved offline", result.report);
    } catch (error) {
      if (id === request) failure(error);
    }
  }
  document.querySelector("#solve").onclick = () => solve();
  document.querySelector("#import-solution").onclick = () => picker.click();
  picker.onchange = () => {
    const file = picker.files[0];
    picker.value = "";
    if (file) solve(file);
  };
  save.onclick = () => {
    if (!solution) return;
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([solution.lock], {type: "text/plain"}));
    link.download = "kforth.solve.lock";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 0);
  };

  let seed = "42";
  async function test() {
    const id = ++request;
    releaseBuild();
    const {root, libraries, names, bundle} = project();
    pending("testing", "Running tests and laws…");
    try {
      bundle?.check(root, libraries);
      const result = await jobs().compile(root, libraries, seed, solution?.lock);
      if (id !== request) return;
      if (result.error) return report(result.diagnostic, names);
      const {summary, failures} = result;
      show(failures.length ? "failed" : "passed", summary.split("\n").at(-1));
      if (summary.includes("--seed")) {
        const label = document.createElement("label");
        const field = document.createElement("input");
        field.id = "seed";
        field.inputMode = "numeric";
        field.value = seed;
        field.oninput = () => field.setCustomValidity("");
        label.append("Seed ", field);
        panel.append(label);
        button("Replay", () => {
          if (!/^[0-9]{1,20}$/.test(field.value) || BigInt(field.value) > 18446744073709551615n) {
            field.setCustomValidity("Use an unsigned 64-bit integer");
            field.reportValidity();
            return;
          }
          seed = field.value;
          test();
        }).id = "replay";
        const copy = button("Copy seed", async () => {
          try {
            await navigator.clipboard.writeText(seed);
            copy.textContent = "Copied";
          } catch {
            field.value = seed;
            field.select();
            copy.textContent = "Seed selected";
          }
        });
        copy.id = "copy-seed";
      }
      for (const item of failures) {
        const text = document.createElement("p");
        text.textContent = item.message + (item.truncated ? "…" : "");
        panel.append(text);
        sites(item, names);
      }
      if (summary.includes("--seed")) {
        const details = document.createElement("p");
        details.textContent = summary.split("\n").slice(0, -1).join("\n");
        panel.append(details);
      }
      button("Close", reset);
    } catch (error) {
      if (id === request) show("error", "Tests stopped", error.message);
    }
  }

  return {compile, test, changed, reset, get current() { return current; }, get resolved() { return solution?.resolved; }};
}

// Keep the selected word and arguments across calls to the same build.
function exportForm(words, invoke, clearResult) {
  const form = document.querySelector("#export-template").content.firstElementChild.cloneNode(true);
  const select = form.querySelector("select");
  const fields = form.querySelector("#arguments");
  const error = form.querySelector("#argument-error");
  for (const word of words) {
    const effect = [...word.inputs, "--"];
    if (word.output) effect.push(word.output);
    select.add(new Option(word.name + " ( " + effect.join(" ") + " )", word.name));
  }

  function inputs() {
    const word = words[select.selectedIndex];
    fields.replaceChildren(...word.inputs.map((type, index) => {
      const input = document.createElement("input");
      input.placeholder = "Arg " + (index + 1);
      input.setAttribute("aria-label", "Argument " + (index + 1) + " (" + type + ")");
      input.setAttribute("aria-describedby", "argument-error");
      input.spellcheck = false;
      return input;
    }));
  }

  function clearError() {
    error.textContent = "";
    fields.querySelector("[aria-invalid]")?.removeAttribute("aria-invalid");
  }

  inputs();
  select.onchange = inputs;
  form.oninput = () => {
    if (!form.isConnected) return;
    clearError();
    clearResult();
  };
  form.onsubmit = event => {
    event.preventDefault();
    if (!form.isConnected) return;
    clearResult();
    clearError();
    const word = words[select.selectedIndex];
    const controls = fields.querySelectorAll("input");
    if (!word || word.inputs.length !== controls.length) {
      error.textContent = "The arguments must match the selected signature.";
      return;
    }
    const args = [];
    for (const [i, field] of controls.entries()) {
      const text = field.value.trim();
      const value = Number(text);
      if (!/^[+-]?[0-9]+$/.test(text) || value < -2147483648 || value > 2147483647) {
        error.textContent = "Argument " + (i + 1) + " needs an integer from -2147483648 to 2147483647.";
        field.setAttribute("aria-invalid", "true");
        field.focus();
        return;
      }
      args.push(value);
    }
    invoke(word.name, args);
  };
  return form;
}
