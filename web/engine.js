// Each instance owns all session state, including text buffers.
export async function connect() {
  const response = await fetch(new URL("./kforth.wasm", import.meta.url));
  if (!response.ok) throw new Error("Cannot load kforth.wasm");
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
  const wasm = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder("utf-8", { fatal: true });

  function request(mode, source) {
    const input = encoder.encode(source);
    const ptr = wasm.prepare(input.length);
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

  return {
    pushImage, preview,
    submit: source => request(0, source),
    run: (source, libraries = []) => libraries.length
      ? request(3, JSON.stringify([source, libraries]))
      : request(1, source),
    inspect: () => request(2, ""),
  };
}
