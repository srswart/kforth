// Each instance owns all session state, including text buffers.
export async function connect(available = () => []) {
  const response = await fetch(new URL("./kforth.wasm", import.meta.url));
  if (!response.ok) throw new Error("Cannot load kforth.wasm");
  const { instance, module } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
  const wasm = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder("utf-8", { fatal: true });

  function request(mode, source) {
    wasm.controls(...available());
    const input = encoder.encode(source);
    const ptr = mode === 4 ? wasm.prepare_task(input.length) : wasm.prepare(input.length);
    if (ptr) {
      new Uint8Array(wasm.memory.buffer, ptr, input.length).set(input);
    }
    // Either call can grow memory, invalidating older views.
    const out = wasm.evaluate(mode, input.length);
    return responseAt(out);
  }

  function responseAt(out) {
    const reply = new Uint8Array(wasm.memory.buffer, out, wasm.reply_size());
    return JSON.parse(decoder.decode(reply));
  }

  // Keep an immutable reference copy for the worker. The REPL and exporter
  // use Rust's own copy, so an edited attachment must block all three actions.
  let current;
  function openBundle(archive, lock) {
    if (!(archive instanceof Uint8Array) || !(lock instanceof Uint8Array) ||
        archive.length > 8 << 20 || lock.length > 4 << 20) {
      throw Error("Choose a bundle up to 8 MiB and a lock up to 4 MiB.");
    }
    const ptr = wasm.prepare_bundle(lock.length, archive.length);
    if (!ptr) throw Error("Cannot allocate bundle input.");
    const input = new Uint8Array(wasm.memory.buffer, ptr, lock.length + archive.length);
    input.set(lock);
    input.set(archive, lock.length);
    const info = responseAt(wasm.open_bundle());
    if (info.error) throw Error(info.error);

    function changed(libraries) {
      return libraries.length !== info.files.length ||
        info.files.some(([, text], i) => libraries[i] !== text);
    }
    function guard(libraries) {
      if (current !== bundle) throw Error("This bundle has been replaced.");
      if (changed(libraries)) throw Error("Locked dependency changed. Restore libraries or open an updated bundle.");
    }
    function check(root, libraries, save = false) {
      guard(libraries);
      const bytes = encoder.encode(root);
      if (bytes.length > 65536) throw Error("Project source exceeds 64 KiB");
      const start = wasm.prepare(bytes.length);
      new Uint8Array(wasm.memory.buffer, start, bytes.length).set(bytes);
      const result = responseAt(wasm.check_bundle(save));
      if (result.error) throw Error(result.error);
      if (save) return new Uint8Array(wasm.memory.buffer, result.ptr, result.size).slice();
    }

    const bundle = {
      root: info.root, packages: info.packages, lock: lock.slice(),
      files: () => info.files.map(file => file.slice()),
      changed, check,
      play(root, libraries) {
        guard(libraries);
        return schedule(7, root);
      },
      close() {
        if (current === bundle) {
          current = null;
          wasm.close_bundle();
        }
      },
    };
    current = bundle;
    return bundle;
  }

  function compile(source, libraries = []) {
    return compileProject(wasm, encoder.encode(JSON.stringify([source, libraries])));
  }

  // Self-contained so the same ABI can run in a separate realm.
  function compileProject(wasm, input, seed) {
    const decoder = new TextDecoder("utf-8", { fatal: true });
    const ptr = wasm.prepare_compile(input.length);
    if (ptr) new Uint8Array(wasm.memory.buffer, ptr, input.length).set(input);
    const out = seed === "solve" ? wasm.solve_project(BigInt(Math.floor(Date.now() / 1000))) : seed === undefined ? wasm.compile_project() : wasm.test_project(BigInt(seed));
    const metadata = new Uint8Array(wasm.memory.buffer, out, wasm.compile_reply_size());
    const result = JSON.parse(decoder.decode(metadata));
    if (!result.error && seed === undefined) {
      // The next compile can reuse this allocation and memory.grow can detach views.
      const start = wasm.artifact_ptr(), size = wasm.artifact_size();
      result.bytes = new Uint8Array(wasm.memory.buffer, start, size).slice();
    }
    return result;
  }

  function pushImage(width, height, rgba) {
    // Guard against implicit truncation when JS numbers cross the i32 boundary.
    if (![width, height].every(n => Number.isInteger(n) && n >= 1 && n <= 1024) ||
        !(rgba instanceof Uint8Array || rgba instanceof Uint8ClampedArray) ||
        rgba.length !== width * height * 4) {
      return {...request(2, ""), error: true, text: "Invalid RGBA image size or data"};
    }
    const ptr = wasm.prepare_image(width, height, rgba.length);
    if (ptr) new Uint8Array(wasm.memory.buffer, ptr, rgba.length).set(rgba);
    return responseAt(wasm.push_image());
  }

  function preview() {
    const ptr = wasm.preview_ptr();
    if (!ptr) return null;
    const width = wasm.preview_width(), height = wasm.preview_height();
    const rgba = new Uint8ClampedArray(wasm.memory.buffer, ptr, width * height * 4).slice();
    return {width, height, rgba};
  }

  // This function runs in a separate realm, including in the offline HTML.
  function workerMain() {
    self.onmessage = ({data: {module, generation, id, job}}) => {
      const vm = new WebAssembly.Instance(module, {}).exports;
      const bytes = new TextEncoder().encode(JSON.stringify(job));
      const ptr = vm.prepare_task(bytes.length);
      if (!ptr) throw Error("worker input limit");
      new Uint8Array(vm.memory.buffer, ptr, bytes.length).set(bytes);
      const out = vm.evaluate(5, bytes.length);
      const result = new Uint8Array(vm.memory.buffer, out, vm.reply_size());
      self.postMessage({generation, id, value: JSON.parse(new TextDecoder().decode(result))});
    };
  }

  let generation = 0;
  const pending = new Set();
  function cancel() {
    generation++;
    for (const finish of pending) finish(null);
  }

  function launch(epoch, id, job) {
    return new Promise(resolve => {
      let worker, url, timer;
      function finish(value) {
        if (!pending.delete(finish)) return;
        clearTimeout(timer);
        worker?.terminate();
        if (url) URL.revokeObjectURL(url);
        resolve(value);
      }
      pending.add(finish);
      try {
        const code = "(" + workerMain.toString() + ")()";
        url = URL.createObjectURL(new Blob([code], {type: "text/javascript"}));
        worker = new Worker(url);
        worker.onmessage = ({data}) => {
          if (epoch === generation && data.generation === epoch && data.id === id) finish(data.value);
        };
        worker.onerror = worker.onmessageerror = () => finish(null);
        timer = setTimeout(() => finish(null), 10000);
        worker.postMessage({module, generation: epoch, id, job});
      } catch {
        finish(null);
      }
    });
  }

  function schedule(mode, source) {
    cancel();
    const epoch = generation;
    if (typeof Worker !== "function") return request(mode, source);
    const ready = [];
    function attempt() {
      const reply = request(4, JSON.stringify([mode, source, ready]));
      if (!reply.jobs) return reply;
      return resume(reply);
    }

    async function resume({jobs, dictionary}) {
      // Each retry begins at the same committed snapshot. Cap retries when
      // the next spawn depends on the preceding join.
      if (ready.length >= 8) return request(mode, source);
      for (let start = 0; start < jobs.length; start += 2) {
        const pair = jobs.slice(start, start + 2);
        const results = await Promise.all(pair.map(async (job, i) => {
          const result = await launch(epoch, ready.length + i, [dictionary, job]);
          if (result == null && generation === epoch) {
            // This attempt must run locally. Release the sibling immediately.
            for (const finish of pending) finish(null);
          }
          return result;
        }));
        if (generation !== epoch) return null;
        if (results.some(value => value == null)) return request(mode, source);
        ready.push(...results);
      }
      return attempt();
    }
    return attempt();
  }

  return {
    pushImage: (...args) => { cancel(); return pushImage(...args); },
    preview, cancel, compile, openBundle, isolated: isolatedJobs(module, compileProject),
    event: data => schedule(6, data),
    enter: source => schedule(0, source),
    play: (source, libraries = []) => libraries.length
      ? schedule(3, JSON.stringify([source, libraries]))
      : schedule(1, source),
    submit: source => { cancel(); return request(0, source); },
    run: (source, libraries = []) => {
      cancel();
      return libraries.length
      ? request(3, JSON.stringify([source, libraries]))
      : request(1, source);
    },
    inspect: () => request(2, ""),
  };
}

// This entire function runs inside a disposable worker. No page or REPL state.
function isolatedWorker(compileProject) {
  function invoke({bytes, name, args}) {
    const program = new WebAssembly.Module(bytes);
    const wasm = new WebAssembly.Instance(program, {}).exports;
    const value = wasm[name](...args) ?? null;
    // Never read the output of a trapped call. A successful call can grow memory.
    let output = "";
    if (wasm.__kf_output_len) {
      const length = wasm.__kf_output_len(), ptr = wasm.__kf_output_ptr();
      if (length < 0 || length > 8192 || (length ? ptr <= 0 : ptr !== 0)) {
        throw Error("Invalid output range");
      }
      const view = new Uint8Array(wasm.memory.buffer, ptr, length);
      output = new TextDecoder("utf-8", {fatal: true, ignoreBOM: true}).decode(view);
    }
    return {value, output};
  }

  self.onmessage = ({data}) => {
    const {id, kind} = data;
    try {
      const result = kind === "compile"
        ? compileProject(new WebAssembly.Instance(data.module, {}).exports, data.input, data.seed)
        : invoke(data);
      self.postMessage({id, result}, result.bytes ? [result.bytes.buffer] : []);
    } catch (error) {
      const failure = error instanceof WebAssembly.RuntimeError && kind === "invoke"
        ? "Wasm trap" : "Worker failed";
      self.postMessage({id, failure});
    }
  };
}

// This lane is independent of the interpreter's spawn/join scheduler. A blocked
// or failed worker must never retry an unbounded operation on the page.
function isolatedJobs(module, compileProject) {
  const compileLimitMs = 10000, callLimitMs = 5000;
  let sequence = 0;
  let cancelActive;

  function cancel() {
    cancelActive?.();
  }

  function launch(job, transfer, limit) {
    const id = ++sequence;
    return new Promise((resolve, reject) => {
      let worker, url, timer;
      const abort = () => finish(null, new DOMException("Stopped", "AbortError"));
      const expired = () => finish(null, new DOMException("Worker timed out", "TimeoutError"));
      const failed = () => finish(null, Error("Worker unavailable"));
      const deadline = performance.now() + limit;

      function finish(result, error) {
        if (cancelActive !== abort) return;
        cancelActive = undefined;
        clearTimeout(timer);
        if (worker) {
          worker.onmessage = worker.onerror = worker.onmessageerror = null;
          worker.terminate();
        }
        if (url) URL.revokeObjectURL(url);
        if (error) reject(error);
        else resolve(result);
      }

      cancelActive = abort;
      try {
        const code = "(" + isolatedWorker.toString() + ")(" + compileProject.toString() + ")";
        url = URL.createObjectURL(new Blob([code], {type: "text/javascript"}));
        worker = new Worker(url);
        worker.onmessage = ({data}) => {
          if (data?.id !== id) return;
          if (performance.now() >= deadline) return expired();
          if (data.failure) finish(null, Error(data.failure));
          else if (data.result) finish(data.result);
          else failed();
        };
        worker.onerror = event => { event.preventDefault(); failed(); };
        worker.onmessageerror = failed;
        timer = setTimeout(expired, limit);
        worker.postMessage({id, ...job}, transfer);
      } catch {
        failed();
      }
    });
  }

  async function compile(source, libraries = [], seed, lock) {
    cancel();
    // Bound the clone before posting. Rust checks the decoded UTF-8 source,
    // including separators, and caps metadata at 512 KiB and Wasm at 1 MiB.
    if (typeof source !== "string" || !Array.isArray(libraries) || libraries.some(s => typeof s !== "string")) {
      throw Error("Expected root and library source strings");
    }
    const size = libraries.reduce((n, text) => n + text.length + 1, source.length);
    if (size > 65536) throw Error("Project source exceeds 64 KiB");
    if (lock != null && (typeof lock !== "string" || lock.length > 65536)) throw Error("Invalid solution lock");
    const input = new TextEncoder().encode(JSON.stringify([source, libraries, lock ?? null]));
    if (input.length > 6 * 65536 + 16) throw Error("Project source exceeds 64 KiB");
    return launch({kind: "compile", module, input, seed}, [input.buffer], compileLimitMs);
  }

  async function invoke(program, name, args = []) {
    cancel();
    const word = program.exports.find(w => w.name === name);
    if (!word || !Array.isArray(args) || args.length !== word.inputs.length ||
        ![...args].every(n => Number.isInteger(n) && n >= -2147483648 && n <= 2147483647)) {
      throw Error("Expected a public export and matching i32 arguments");
    }
    if (!(program.bytes instanceof Uint8Array) || !program.bytes.length || program.bytes.length > 1048576) {
      throw Error("Invalid module size");
    }
    // Transferring the saved artifact itself would detach it before a retry.
    const bytes = program.bytes.slice();
    return launch({kind: "invoke", bytes, name, args}, [bytes.buffer], callLimitMs);
  }

  return {compile, invoke, cancel};
}
