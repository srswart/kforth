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

  function compile(source, libraries = []) {
    return compileProject(wasm, encoder.encode(JSON.stringify([source, libraries])));
  }

  // Self-contained so the same ABI can run in a separate realm.
  function compileProject(wasm, input) {
    const decoder = new TextDecoder("utf-8", { fatal: true });
    const ptr = wasm.prepare_compile(input.length);
    if (ptr) new Uint8Array(wasm.memory.buffer, ptr, input.length).set(input);
    const out = wasm.compile_project();
    const metadata = new Uint8Array(wasm.memory.buffer, out, wasm.compile_reply_size());
    const result = JSON.parse(decoder.decode(metadata));
    if (!result.error) {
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
    preview, cancel, compile,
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
