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

  return {
    submit: source => request(0, source),
    run: source => request(1, source),
    inspect: () => request(2, ""),
  };
}
