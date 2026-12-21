// One core instance per target. The HTTP status belongs to the preceding handle.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { exports: api } = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])));
const encoder = new TextEncoder();
const game = '{"rolls":[10,7,3,9,0,10,0,8,8,2,0,6,10,10,10,8,1]}';
for (const [request, status, reply] of [
  [game, 200, '{"score":167,"complete":true}'],
  ['{"rolls":[7,4]}', 422, '{"error":"too_many_pins","roll":1}'],
  [game, 200, '{"score":167,"complete":true}'],
]) {
  const bytes = encoder.encode(request);
  const input = api.cabi_realloc(0, 0, 1, bytes.length);
  new Uint8Array(api.memory.buffer).set(bytes, input);
  const record = api.handle(input, bytes.length);
  const [ptr, len] = new Uint32Array(api.memory.buffer, record, 2);
  assert.deepEqual(new Uint8Array(api.memory.buffer, ptr, len), encoder.encode(reply));
  api.cabi_post_handle(record);
  assert.equal(api.status(), status);
}
