// Syntax colors are decorative. Rust is the sole parser and checker.
const demo = JSON.parse(document.querySelector("#library-demo").textContent);
// A file list names the root followed by its editable library attachments.
const samples = {
  "Getting started": `: square ( i32 -- i32 )
    dup * ;

: greet ( String -- String )
    "!" append ;

7 square
"Hello, kforth" string greet
& len`,
  "Goal words": demo["goal.kf"],
  "Contracts and laws": demo["contracts.kf"],
  "Click counter": demo["counter.kf"],
  "Moving marker": ["marker.kf", "grid.kf"],
  "Modules and libraries": ["combined.kf", "base.kf", "double.kf", "triple.kf"],
  "Sequence sum": ["sequence-sum.kf", "sequences.kf"],
  "Word frequency": ["word-frequency.kf", "sequences.kf", "maps.kf"],
  "Ordered maps": ["map-demo.kf", "maps.kf"],
  "Typed sequences": ["sequence-demo.kf", "sequences.kf"],
  "Text and bytes": ["ranges.kf", "text.kf", "bytes.kf"],
  "Numeric helpers": ["clamp.kf", "numeric.kf"],
  "Worker isolation": `0 variable count

export : spin ( -- )
    BEGIN 0 UNTIL ;

export : tick ( -- i32 )
    count @ 1+ dup count ! 65 emit ;

export : risky ( -- i32 )
    88 emit 1 count ! 7 0 / ;`,
  "Tasks and channels": demo["tasks.kf"],
  "Records and generics": `record: Label (
  text String
) ;

generic: keep ( T -- T ) ;

: measure ( i32 -- i32 )
  keep
  "café" string Label keep
  Label.text & len nip + ;

37 measure`,
  "Stack words": `\\ Combine two digits
: Pack-Pair ( i32 i32 -- i32 )
    SWAP 10 * + ;

1 2 3 4
2SWAP       ( 3 4 1 2 )
pack-pair   ( 3 4 12 )
DEPTH`,
  "Numbers and flags": `\\ Light up for the first 10s
: brightness ( i32 -- i32 )
    0 10 WITHIN 255 AND ;

125 60 /MOD    ( sec min )
SWAP           ( min sec )
DUP brightness ( min sec LED )`,
  "Guarded division": `: share ( i32 -- i32 )
    dup 0= IF
        drop 0
    ELSE
        100 swap /
    THEN ;

0 share  4 share  -5 share`,
  "Loops and sums": `: sum-to ( i32 -- i32 )
    0 >R
    BEGIN dup 0> WHILE
        dup R> + >R
        1-
    REPEAT
    drop R> ;

0 sum-to 1 sum-to 4 sum-to`,
  "Compile-time code": `[ 4 5 * ] constant base
compiler: double!
  ( i32 -- i32 )
  postpone dup postpone + ;

define: boost captures(
  n i32
  step code( i32 -- i32 )
) ( i32 -- i32 )
  param n + splice step ;

[ base { double! } ]
make boost lift
1 lift`,
  "Checksums": `\\ Read the same text twice
"123456789" string
& crc32
swap & len`,
  "Defining words": `define: adder ( i32 -- i32 )
  param + ;
[ 6 7 * ] make adder add-42
2 make adder add-2

: dispatch ( i32 -- i32 )
  1 swap IF ' add-42
  ELSE ' add-2 THEN execute ;

1 dispatch 0 dispatch`,
  "Cells and buffers": `4 constant count
0 variable sum
4 buffer: data

data take-buffer count
BEGIN dup 0> WHILE
  >R &mut R@ 1- R@ b!
  & R@ 1- b@ sum @ + sum !
  R> 1-
REPEAT drop data ! sum @`,
  "Console output": `export : gap ( i32 -- )
    65 emit spaces
    66 emit cr ;

export : report ( -- i32 )
    3 gap 0 gap
    7 dup . cr ;

: main ( -- i32 ) report ;`,
  "Image studio": `: negative ( Image -- Image )
    &mut invert ;

sample`,
  "Arithmetic": `export : square ( i32 -- i32 )
    dup * ;

export : calculate ( i32 i32 -- i32 )
    + square ;

: main ( -- i32 )
    3 4 calculate ;`,
  "String ownership": `: greet ( String -- String )
    "!" append ;

"Hello" string
clone greet`,
  "Borrowing": `: greet ( String -- String )
    "!" append ;

export : message_size ( -- i32 )
    "Hi" string greet
    &mut "?" push
    & len swap drop ;

: main ( -- i32 )
    message_size ;`,
  "Borrow conflict": `"Hi" string
& swap drop`,
};

const source = document.querySelector("#source");
const paint = document.querySelector("#highlight");
const numbers = document.querySelector("#numbers");
const filename = document.querySelector("#filename");
const choices = document.querySelector("#choices");
const examples = document.querySelector("#examples");
const position = document.querySelector("#location");

function move() {
  paint.style.transform = `translate(${-source.scrollLeft}px, ${-source.scrollTop}px)`;
  numbers.style.transform = `translateY(${-source.scrollTop}px)`;
}

function cursor() {
  const before = source.value.slice(0, source.selectionStart).split("\n");
  position.textContent = `Ln ${before.length}, Col ${Array.from(before.at(-1)).length + 1}`;
  for (const box of [paint, numbers]) {
    box.querySelector(".active")?.classList.remove("active");
    if (document.activeElement === source) box.children[before.length - 1]?.classList.add("active");
  }
}

const declarations = new Set(["constant", "variable", "buffer:"]);
const keywords = new Set(["goal:", "using:", "loops:", "law:", "requires{", "ensures{", "assume{", "test:", "t{", "}t", "->", "trap", "module:", ";module", "pub", "use:", "map:", "sequence:", "record:", "generic:", "compiler:", "literal", "postpone", "captures(", "code(", "{", "}", ":", ";", "export", "define:", "[", "]", "make", "'", ...declarations]);

export function setBuiltins(words) {
  for (const {name, user} of words) {
    if (!user) keywords.add(name.toLowerCase());
  }
  highlight();
}

function highlight() {
  paint.replaceChildren();
  numbers.replaceChildren();
  let name = false;
  let expectSignature = false;
  let signature = false;
  let captures = false;
  let comment = false;
  for (const [index, text] of source.value.split("\n").entries()) {
    const number = document.createElement("span");
    number.textContent = index + 1;
    numbers.append(number);
    const line = document.createElement("span");
    line.className = "line";
    const tokens = /r#".*?(?:"#|$)|"[^"]*"?|\s+|\S+/gyu;
    while (tokens.lastIndex < text.length) {
      const start = tokens.lastIndex;
      const span = document.createElement("span");
      if (comment || (text[start] === "(" && !expectSignature)) {
        const end = text.indexOf(")", start);
        comment = end === -1;
        tokens.lastIndex = comment ? text.length : end + 1;
        span.className = "comment";
      } else if (text[start] === "\\") {
        tokens.lastIndex = text.length;
        span.className = "comment";
      } else {
        const [token] = tokens.exec(text);
        if (!token.trim()) {
          line.append(token);
          continue;
        }
        const lower = token.toLowerCase();
        if (lower === "captures(") captures = true;
        if (expectSignature && token === "(") signature = true;
        if (signature) span.className = "signature";
        else if (name) span.className = "name";
        else if (token.startsWith('"') || token.startsWith('r#"')) span.className = "string";
        else if (/^[+-]?\d+$/.test(token)) span.className = "number";
        else if (keywords.has(token.toLowerCase())) span.className = "keyword";
        expectSignature = [":", "goal:", "law:", "record:", "generic:", "define:", "compiler:"].includes(name);
        if (token === ")") {
          if (captures && !signature) {
            captures = false;
            expectSignature = true;
          }
          signature = false;
        }
        if (captures && lower === "code(") signature = true;
        if (name === "make") name = "generated";
        else name = ["module:", "use:", ":", "test:", "law:", "goal:", "map:", "sequence:", "record:", "generic:", "define:", "compiler:", "make", "'"].includes(lower) || declarations.has(lower) ? lower : false;
      }
      span.textContent = text.slice(start, tokens.lastIndex);
      line.append(span);
    }
    paint.append(line);
  }
  move();
  cursor();
}

// The compiler numbers the root zero, then libraries in attachment order.
let locked = null;
let projectFiles = [];
let active = 0;
let selection = 0;

export function project() {
  return {
    bundle: locked,
    names: projectFiles.map(([name]) => name),
    root: projectFiles[0][1],
    libraries: projectFiles.slice(1).map(([, text]) => text),
  };
}

async function readFile(file) {
  const text = new TextDecoder("utf-8", {fatal: true}).decode(await file.arrayBuffer());
  // Compile the same line endings the textarea will display on first opening.
  return [file.name, text.replace(/\r\n?/g, "\n")];
}

function showFile(index) {
  active = index;
  filename.textContent = filename.title = projectFiles[index][0];
  document.querySelector("#back-root").hidden = index === 0;
  document.querySelector("#open").hidden = index !== 0;
  source.value = projectFiles[index][1];
  source.setSelectionRange(0, 0);
  source.scrollTop = source.scrollLeft = 0;
  highlight();
}

export function reveal(site) {
  if (site.source !== active) showFile(site.source);
  // Rust spans count UTF-8 bytes. Textarea selections count UTF-16 code units.
  const bytes = new TextEncoder().encode(source.value);
  const decoder = new TextDecoder("utf-8", {ignoreBOM: true});
  const offset = end => decoder.decode(bytes.subarray(0, end)).length;
  source.focus();
  source.setSelectionRange(offset(site.start), offset(site.end));
  cursor();
}

function menu(open) {
  examples.setAttribute("aria-expanded", String(open));
  choices.hidden = !open;
  if (open) choices.scrollTop = 0;
}

export function setupEditor(run, onError, changed, openBundle) {
  function replace(root, libraries, bundle = null) {
    selection++;
    if (locked !== bundle) locked?.close();
    locked = bundle;
    projectFiles = [root, ...libraries];
    showFile(0);
    listLibraries(libraries);
    showBundle();
    changed();
  }
  replace(["main.kf", samples["Getting started"]], []);
  source.addEventListener("input", () => {
    selection++;
    projectFiles[active][1] = source.value;
    if (locked && active !== 0) showIntegrity();
    changed();
    highlight();
  });
  source.addEventListener("scroll", move);
  for (const event of ["selectionchange", "focus", "blur", "keyup", "click"]) {
    source.addEventListener(event, cursor);
  }
  source.addEventListener("keydown", e => {
    if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      if (e.shiftKey) document.querySelector("#compile").click();
      else run();
    }
  });
  for (const [name, sample] of Object.entries(samples)) {
    const button = document.createElement("button");
    button.textContent = name;
    button.onclick = () => {
      if (Array.isArray(sample)) {
        const [root, ...libraries] = sample.map(file => [file, demo[file]]);
        replace(root, libraries);
      } else {
        replace(["main.kf", sample], []);
      }
      menu(false);
      source.focus();
    };
    choices.append(button);
  }
  examples.onclick = () => menu(choices.hidden);
  document.addEventListener("click", e => {
    if (!e.target.closest(".menu")) menu(false);
  });
  document.addEventListener("keydown", e => {
    if (e.key === "Escape" && !choices.hidden) {
      menu(false);
      examples.focus();
    }
  });
  document.querySelector("#back-root").onclick = () => {
    showFile(0);
    source.focus();
  };
  const upload = document.querySelector("#upload");
  document.querySelector("#open").onclick = () => upload.click();
  upload.onchange = async () => {
    const file = upload.files[0];
    if (!file) return;
    upload.value = "";
    const request = ++selection;
    try {
      if (file.size > 65536) throw new Error("Choose a .kf file up to 64 KiB.");
      const root = await readFile(file);
      if (selection === request) replace(root, projectFiles.slice(1), locked);
    } catch (error) {
      if (selection === request) onError(error.message);
    }
  };
  document.querySelector("#save").onclick = () => download(...projectFiles[active]);
  setupLibraries(libraries => replace(projectFiles[0], libraries));
  setupBundles(openBundle, replace);
}

function download(name, text) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([text], {type: typeof text === "string" ? "text/plain" : "application/octet-stream"}));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

const byId = id => document.getElementById(id);

function showIntegrity() {
  const dirty = locked?.changed(project().libraries);
  byId("save-bundle").disabled = !!dirty;
  byId("restore-bundle").hidden = !dirty;
  byId("libraries").dataset.locked = locked ? (dirty ? "edited" : "verified") : "";
  byId("bundle-state").textContent = dirty ? "Dependency changed" : "Verified dependencies";
  if (locked) byId("libraries").textContent = dirty ? "Libraries · edited" : "Libraries · locked";
}

function showBundle() {
  showIntegrity();
  byId("bundle-info").hidden = !locked;
  byId("loose-libraries").hidden = !!locked;
  byId("choose-libs").hidden = !!locked;
  byId("clear-libs").textContent = locked ? "Remove libraries and lock" : "Remove all";
  byId("bundle-error").textContent = "";
  byId("package-list").replaceChildren(...(locked?.packages ?? []).map(pkg => {
    const row = document.createElement("li");
    row.textContent = pkg.name + " " + pkg.version + " · " + pkg.modules.join(", ");
    return row;
  }));
}

function setupBundles(openBundle, replace) {
  const dialog = byId("library-dialog");
  const archive = byId("bundle-file"), lock = byId("bundle-lock");
  const error = byId("bundle-error");
  const open = byId("open-bundle");
  function update() {
    selection++;
    error.textContent = "";
    open.disabled = !(archive.files.length && lock.files.length);
  }
  archive.onchange = lock.onchange = update;
  function activate(bytes, expected) {
    const bundle = openBundle(bytes, expected);
    replace(["main.kf", bundle.root], bundle.files(), bundle);
    archive.value = lock.value = "";
    update();
    byId("bundle-info").scrollIntoView({block: "nearest"});
  }
  open.onclick = async () => {
    const request = ++selection;
    const file = archive.files[0], trusted = lock.files[0];
    error.textContent = "";
    try {
      if (file.size > 8 << 20 || trusted.size > 4 << 20) {
        throw Error("Choose a bundle up to 8 MiB and a lock up to 4 MiB.");
      }
      const [bytes, expected] = await Promise.all([file.arrayBuffer(), trusted.arrayBuffer()]);
      if (selection === request && dialog.open) activate(new Uint8Array(bytes), new Uint8Array(expected));
    } catch (e) {
      if (selection === request && dialog.open) error.textContent = e.message;
    }
  };
  for (const button of dialog.querySelectorAll("[data-bundle]")) {
    button.onclick = () => {
      selection++;
      try {
        const encode = text => new TextEncoder().encode(text);
        activate(encode(demo[button.dataset.bundle]), encode(demo["kforth.lock"]));
      } catch (e) {
        error.textContent = e.message;
      }
    };
  }
  byId("restore-bundle").onclick = () => replace(projectFiles[0], locked.files(), locked);
  byId("save-lock").onclick = () => download("kforth.lock", locked.lock);
  byId("save-bundle").onclick = () => {
    const {root, libraries} = project();
    try {
      download("project.kfb", locked.check(root, libraries, true));
    } catch (e) {
      error.textContent = e.message;
    }
  };
}

const standardModules = document.querySelectorAll("button[data-standard]");

function listLibraries(files) {
  document.querySelector("#libraries").textContent = files.length ? "Libraries · " + files.length : "Libraries";
  document.querySelector("#clear-libs").disabled = !files.length;
  for (const button of standardModules) {
    button.disabled = files.some(([name]) => name.toLowerCase() === button.dataset.standard);
  }
  document.querySelector("#choose-libs").textContent = files.length ? "Replace files" : "Choose files";
  document.querySelector("#library-error").textContent = "";
  const list = document.querySelector("#library-list");
  list.replaceChildren();
  for (const [index, file] of files.entries()) {
    const item = document.createElement("details");
    const title = document.createElement("summary");
    const body = document.createElement("pre");
    const save = document.createElement("button");
    const edit = document.createElement("button");
    title.textContent = file[0];
    body.textContent = file[1];
    edit.className = "edit-library";
    edit.textContent = "Edit in editor";
    edit.onclick = () => {
      document.querySelector("#library-dialog").close();
      showFile(index + 1);
      source.focus();
    };
    save.textContent = "Download file";
    save.onclick = () => download(...file);
    item.append(title, body, edit, save);
    list.append(item);
  }
}

function setupLibraries(setLibraries) {
  const picker = document.querySelector("#library-input");
  const dialog = document.querySelector("#library-dialog");
  document.querySelector("#libraries").onclick = () => {
    // A queued close event can arrive after a subsequent root file pick.
    // Retire previous reads synchronously when opening this dialog instead.
    selection++;
    dialog.querySelectorAll("pre").forEach((pre, i) => { pre.textContent = projectFiles[i + 1][1]; });
    dialog.showModal();
  };
  document.querySelector("#clear-libs").onclick = () => setLibraries([]);
  for (const button of standardModules) {
    const name = button.dataset.standard;
    button.onclick = () => setLibraries([...projectFiles.slice(1), [name, demo[name]]]);
  }
  document.querySelector("#choose-libs").onclick = () => picker.click();
  picker.onchange = async () => {
    const files = Array.from(picker.files);
    picker.value = "";
    if (!files.length) return;
    const request = ++selection;
    try {
      if (files.reduce((sum, file) => sum + file.size + 1, 0) > 65536) {
        throw new Error("Choose at most 64 KiB of library source.");
      }
      const loaded = await Promise.all(files.map(readFile));
      if (selection === request) setLibraries(loaded);
    } catch (error) {
      if (selection === request) document.querySelector("#library-error").textContent = error.message;
    }
  };
}
