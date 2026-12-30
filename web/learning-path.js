// Keep each notebook mounted so travelling the path preserves this visit's edits.
export function setupLearningPath(
  lessons,
  { getEngine, checked, stack, leaveBowling },
) {
  const libraries = JSON.parse(document.querySelector("#lesson-libraries").textContent);
  const main = document.querySelector("#course");
  const bowling = document.querySelector("#start");
  const home = document.body.dataset.home || "bowling";
  const index = main.querySelector("#path-index");
  const list = index.querySelector("ol");
  const panels = new Map();
  let active;
  let pending;

  function element(tag, text, className) {
    const el = document.createElement(tag);
    if (text !== undefined) el.textContent = text;
    if (className) el.className = className;
    return el;
  }

  function link(text, id, className) {
    const anchor = element("a", text, className);
    anchor.href = "#" + id;
    return anchor;
  }

  function prose(text) {
    const p = element("p");
    for (const [index, part] of text.split("`").entries()) {
      p.append(
        index % 2 ? element("code", part) : document.createTextNode(part),
      );
    }
    return p;
  }

  function disclosure(title, text, tag = "p") {
    const details = element("details");
    details.append(
      element("summary", title),
      tag === "p" ? prose(text) : element(tag, text),
    );
    return details;
  }

  function entry(id, title, description, label) {
    const row = element("li");
    const anchor = link("", id, "path-entry");
    const copy = element("span");
    copy.append(element("strong", title), element("span", description));
    const pass = element("span", "", "pass");
    const arrow = element("span", "→");
    arrow.setAttribute("aria-hidden", "true");
    anchor.append(element("span", label, "ordinal"), copy, pass, arrow);
    row.append(anchor);
    list.append(row);
    return pass;
  }

  function cancel() {
    if (!pending) return;
    getEngine()?.isolated.cancel();
    pending.output.textContent = "Run again";
    pending.output.dataset.state = "stale";
    pending.button.disabled = false;
    pending = null;
  }

  async function run(cell, field, button, output, pass) {
    cancel();
    const engine = getEngine();
    if (!engine) return;
    const request = { button, output };
    pending = request;
    button.disabled = true;
    output.dataset.state = "running";
    output.textContent = "Running…";
    try {
      const libs = (cell.libraries || []).map((name) => libraries[name]);
      let source = field.value;
      if (cell.wrapper)
        source = [cell.wrapper[0], source, cell.wrapper[1]].join("\n");
      if (cell.checks) source += "\n" + cell.checks;
      if (cell.checks || cell.mode === "test") {
        const result = checked(await engine.isolated.compile(source, libs, "42"));
        if (pending !== request) return;
        const passed = result.failures.length === 0;
        output.dataset.state = passed ? "done" : "error";
        output.textContent = [
          result.summary.trim(),
          ...result.failures.map((f) => f.message),
        ].join("\n");
        if (cell.checks) pass.textContent = passed ? "Checked" : "";
      } else {
        const result = checked(engine.run([...libs, source].join("\n")));
        output.dataset.state = "done";
        output.textContent = [result.output, "Stack   " + stack(result)]
          .filter(Boolean)
          .join("\n");
      }
    } catch (error) {
      if (pending !== request) return;
      output.dataset.state = "error";
      output.textContent = error.message;
    } finally {
      if (pending === request) {
        button.disabled = false;
        pending = null;
      }
    }
  }

  function activity(lesson, cell, n, pass) {
    const section = element("section");
    section.append(element("h2", cell.title), prose(cell.prompt));
    const box = element(
      "div",
      undefined,
      cell.checks ? "cell challenge" : "cell",
    );
    const field = element("textarea");
    field.id = lesson.id + "-cell-" + (n + 1);
    field.value = cell.source;
    field.spellcheck = false;
    field.rows = cell.source.split("\n").length;
    const label = element(
      "label",
      cell.checks ? "Your challenge" : "Try the source",
    );
    label.htmlFor = field.id;
    box.append(label);
    if (cell.wrapper) box.append(element("pre", cell.wrapper[0]));
    box.append(field);
    if (cell.wrapper) box.append(element("pre", cell.wrapper[1]));
    if (cell.checks)
      box.append(disclosure("Inspect the three checks", cell.checks, "pre"));
    const button = element(
      "button",
      cell.checks
        ? "Check my word"
        : cell.mode === "test"
          ? "Run tests"
          : "Run cell",
      "run",
    );
    button.disabled = !getEngine();
    const output = element("output");
    output.setAttribute("aria-live", "polite");
    button.onclick = () => run(cell, field, button, output, pass);
    field.oninput = () => {
      if (pending?.output === output) cancel();
      if (output.dataset.state) {
        output.textContent = "Edited · run again";
        output.dataset.state = "stale";
      }
      if (cell.checks) pass.textContent = "";
    };
    field.onkeydown = (event) => {
      if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
        event.preventDefault();
        button.click();
      }
    };
    box.append(button, output);
    section.append(box, disclosure("Worked answer", cell.answer));
    return section;
  }

  for (const [i, lesson] of lessons.entries()) {
    const pass = entry(
      lesson.id,
      lesson.title,
      lesson.outcome,
      String(i + 1).padStart(2, "0"),
    );
    const panel = element("article", undefined, "path-lesson");
    panel.hidden = true;
    panel.id = "lesson-" + lesson.id;
    const back = link("Learning path", "path", "crumb");
    panel.append(
      back,
      element(
        "div",
        `Foundations · Lesson ${i + 1} of ${lessons.length}`,
        "overline",
      ),
      element("h1", lesson.title),
      element("p", lesson.intro, "lesson-intro"),
    );
    for (const [n, cell] of lesson.cells.entries())
      panel.append(activity(lesson, cell, n, pass));
    panel.append(disclosure("Inside knotforth", lesson.inside));
    const next = lessons[i + 1];
    panel.append(
      link(
        "Next → " + (next?.title || "The bowling notebook"),
        next?.id || "bowling",
        "continue",
      ),
    );
    main.append(panel);
    panels.set(lesson.id, panel);
  }
  entry(
    "bowling",
    "How many pins are left?",
    "Review a proposed word, catch a state bug and download a working Wasm module.",
    "Lab",
  );

  function route() {
    const hash = location.hash.slice(1);
    const dest = hash || home;
    const panel = panels.get(dest);
    const isIndex = dest === "path";
    const isBowling = !panel && !isIndex;
    const next = isBowling ? "bowling" : dest;
    if (active === next) return;
    if (active === "bowling") leaveBowling();
    cancel();
    bowling.hidden = !isBowling;
    main.hidden = isBowling;
    index.hidden = !isIndex;
    for (const item of panels.values()) item.hidden = item !== panel;
    const title = (isBowling ? bowling : isIndex ? index : panel).querySelector(
      "h1",
    );
    document.title = title.textContent.trim() + " · knotforth";
    if (active || hash) {
      // Existing capstone cell fragments remain valid direct links.
      const fragment =
        isBowling &&
        [...bowling.querySelectorAll("section[id]")].find(
          (section) => section.id === hash,
        );
      const target = fragment || title;
      target.tabIndex = -1;
      target.focus({ preventScroll: true });
      if (fragment)
        fragment.scrollIntoView({ block: "start", behavior: "instant" });
      else window.scrollTo({ top: 0, behavior: "instant" });
    }
    active = next;
  }
  window.addEventListener("hashchange", route);
  route();
}
