import assert from 'node:assert/strict';
import { hrtime } from 'node:process';

export const settings = { rounds: 7, warmup: 100_000, calls: 1_000_000, repl: [1, 100] };
export const workloads = { math: 'calculate', numbers: 'signed-pair' };

// A small table lets us use exact BigInt arithmetic outside the timed loop.
export function inputs(name) {
    const pairs = [[3, 4], [4, 4], [-7, 2], [7, -2], [-2147483648, -1],
        [2147483647, 1], [0, 3], [46341, -9]];
    for (let i = pairs.length; i < 256; i++)
        pairs.push([Math.imul(i, 1664525) ^ 0x569abcd1, (i - 128) || 257]);
    const expected = Int32Array.from(pairs, ([x, y]) => {
        const a = BigInt(x), b = BigInt(y);
        const answer = name === 'math' ? (a + b) ** 2n : a % b - a / b;
        return Number(BigInt.asIntN(32, answer));
    });
    assert.notEqual(expected[0], expected[1]);
    return { pairs, expected };
}

export function timed(fn) {
    const start = hrtime.bigint();
    const value = fn();
    return [value, Number(hrtime.bigint() - start)];
}

export function verify(results, pairs, expected) {
    for (let i = 0; i < results.length; i++) {
        const j = i % expected.length;
        if (results[i] !== expected[j])
            assert.fail('mismatch at ' + pairs[j] + ', got ' + results[i] + ', want ' + expected[j]);
    }
}

export function instantiate(bytes) {
    return new WebAssembly.Instance(bytes instanceof WebAssembly.Module ? bytes : new WebAssembly.Module(bytes));
}

export function measure(bytes, name) {
    const { pairs, expected } = inputs(name);
    const a = Int32Array.from(pairs, pair => pair[0]);
    const b = Int32Array.from(pairs, pair => pair[1]);
    const [module, compile] = timed(() => new WebAssembly.Module(bytes));
    const [instance, instantiate] = timed(() => new WebAssembly.Instance(module));
    const fn = instance.exports[workloads[name]];
    const [first, firstCall] = timed(() => fn(a[0], b[0]));
    assert.equal(first, expected[0]);
    const results = new Int32Array(settings.calls);
    function batch(n) {
        const start = hrtime.bigint();
        for (let i = 0; i < n; i++) {
            const j = i & (a.length - 1);
            results[i] = fn(a[j], b[j]);
        }
        const elapsed = Number(hrtime.bigint() - start);
        verify(results.subarray(0, n), pairs, expected);
        return elapsed;
    }
    batch(settings.warmup);
    return { compile, instantiate, firstCall, batch: batch(settings.calls) };
}

export function compare(rust, direct) {
    const ordered = xs => [...xs].sort((a, b) => a - b);
    const a = ordered(rust), b = ordered(direct);
    const mid = Math.floor(a.length / 2);
    const change = (b[mid] - a[mid]) / a[mid];
    const clear = Math.abs(change) >= 0.20 && (a.at(-1) < b[0] || b.at(-1) < a[0]);
    return { median: a[mid], min: a[0], max: a.at(-1), change, clear };
}
