// Exercise the exchange protocol repeatedly in one raw core instance.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { exports: api } = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])));
const memory = () => new Uint8Array(api.memory.buffer);
const trap = fn => assert.throws(fn, WebAssembly.RuntimeError);

function input(bytes) {
  const p = api.cabi_realloc(0, 0, 1, bytes.length);
  memory().set(bytes, p);
  return [p, bytes.length];
}

function read(record) {
  const [p, n] = new Uint32Array(api.memory.buffer, record, 2);
  return Array.from(memory().slice(p, p + n));
}

for (const bytes of [[], [0], [0, 255, 7], [195, 169]]) {
  const record = api["reverse-bytes"](...input(bytes));
  assert.deepEqual(read(record), bytes.slice().reverse());
  api["cabi_post_reverse-bytes"](record);
}
let p = api.cabi_realloc(0, 0, 1, 2);
memory().set([65, 66], p);
p = api.cabi_realloc(p, 2, 1, 3);
memory()[p + 2] = 67;
const r = api["echo-text"](p, 3);
assert.deepEqual(read(r), [65, 66, 67]);
trap(() => api["calls-so-far"]());
trap(() => api["cabi_post_reverse-bytes"](r));
assert.deepEqual(read(r), [65, 66, 67]);
api["cabi_post_echo-text"](r);
trap(() => api["cabi_post_echo-text"](r));

trap(() => api["echo-text"](...input([255])));
trap(() => api["remember-text"](...input([195, 169]), 1)); // split inside é
assert.equal(api["calls-so-far"](), 0);
const ok = api["remember-text"](...input([195, 169]), 2);
assert.deepEqual(read(ok), [195, 169]);
api["cabi_post_remember-text"](ok);
assert.equal(api["calls-so-far"](), 1);

trap(() => api.cabi_realloc(0, 0, 1, (1 << 20) + 1));
const last = api["echo-text"](...input(new Uint8Array(1 << 20)));
assert.equal(new Uint32Array(api.memory.buffer, last, 2)[1], 1 << 20);
api["cabi_post_echo-text"](last);

const encoder = new TextEncoder();
for (const value of ["", "\0", "é水🙂", "\u007f\u0080\u07ff\u0800\ud7ff\ue000\uffff\u{10000}\u{10ffff}"]) {
  const bytes = encoder.encode(value);
  const record = api["echo-text"](...input(bytes));
  assert.deepEqual(read(record), [...bytes]);
  api["cabi_post_echo-text"](record);
}
for (const bytes of [[0x80], [0xc0, 0x80], [0xe0, 0x9f, 0xbf], [0xed, 0xa0, 0x80],
                     [0xf0, 0x8f, 0xbf, 0xbf], [0xf4, 0x90, 0x80, 0x80], [0xf0, 0x90]]) {
  trap(() => api["echo-text"](...input(bytes)));
}

// Scalar calls can allocate guest scratch between staging and lifting.
const left = input([1, 0, 3]);
let right = input(encoder.encode("é"));
assert.equal(api["fresh-size"](65536), 65536);
right = [api.cabi_realloc(...right, 1, 4), 4];
assert.deepEqual([...memory().slice(right[0], right[0] + 4)], [195, 169, 0, 0]);
assert.equal(api["mixed-size"](...left, 100, ...right), 107);
const staged = input([7]);
trap(() => api["mixed-size"](...staged, 0, ...staged));
trap(() => api["echo-bytes"](...staged));

const mib = 1 << 20;
for (let i = 0; i < 4; i++) api.cabi_realloc(0, 0, 1, mib);
trap(() => api.cabi_realloc(0, 0, 1, 1));
for (let i = 0; i < 16; i++) api.cabi_realloc(0, 0, 1, 1);
trap(() => api.cabi_realloc(0, 0, 1, 1));
const lastBytes = api["echo-bytes"](...input([255, 0]));
trap(() => api.cabi_realloc(0, 0, 1, 1));
assert.deepEqual(read(lastBytes), [255, 0]);
api["cabi_post_echo-bytes"](lastBytes);

// Result preparation and persistent-store commit must succeed as one call.
trap(() => api["over-retained"]());
assert.equal(api["calls-so-far"](), 1);
