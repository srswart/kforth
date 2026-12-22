// One complete process invocation, using the same import-free engine as the Wasm performance suite.
import { readFileSync } from 'node:fs';
import { instantiate } from './measure.mjs';

const instance = instantiate(new WebAssembly.Module(readFileSync(process.argv[2])));
console.log(instance.exports['bench-run']());
