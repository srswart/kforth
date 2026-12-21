// One core instance per target. The HTTP status belongs to the preceding handle.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { exports: api } = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])));
const encoder = new TextEncoder();
const game = '{"rolls":[10,7,3,9,0,10,0,8,8,2,0,6,10,10,10,8,1]}';

function request(bytes) {
  const input = api.cabi_realloc(0, 0, 1, bytes.length);
  new Uint8Array(api.memory.buffer).set(bytes, input);
  const record = api.handle(input, bytes.length);
  const [ptr, len] = new Uint32Array(api.memory.buffer, record, 2);
  const reply = new Uint8Array(api.memory.buffer, ptr, len).slice();
  api.cabi_post_handle(record);
  return [api.status(), reply];
}
if (process.argv[3] === "--files") {
  for (const file of process.argv.slice(4)) {
    const [status, reply] = request(fs.readFileSync(file));
    const header = Buffer.alloc(8);
    header.writeUInt32LE(status);
    header.writeUInt32LE(reply.length, 4);
    process.stdout.write(header);
    process.stdout.write(reply);
  }
  return;
}
for (const [body, status, reply] of [
  [game, 200, '{"score":167,"complete":true}'],
  ['{"rolls":[7,4]}', 422, '{"error":"too_many_pins","roll":1}'],
  [game, 200, '{"score":167,"complete":true}'],
]) {
  assert.deepEqual(request(encoder.encode(body)), [status, encoder.encode(reply)]);
}

if (process.argv.includes("--bench")) {
  const bytes = encoder.encode(game);
  for (let i = 0; i < 3000; i++) request(bytes);
  const samples = [];
  for (let i = 0; i < 20000; i++) {
    const start = process.hrtime.bigint();
    request(bytes);
    samples.push(Number(process.hrtime.bigint() - start));
  }
  samples.sort((a,b) => a-b);
  console.log("owned request, four core calls, median µs:", samples[samples.length >> 1] / 1000);
}
