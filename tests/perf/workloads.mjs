// The two Phase 15 programs keep their original timed loop in measure.mjs.
import assert from 'node:assert/strict';
import { inputs, settings, timed, verify, workloads } from './measure.mjs';

export const programs = {
    math: { source: 'examples/math.kf', word: workloads.math },
    numbers: { source: 'examples/numbers.kf', word: workloads.numbers },
    branch: { source: 'examples/guard.kf', word: 'share', args: [0, 4, -5, 3, 0, -3, 1, -1] },
    buffer: { source: 'tests/fixtures/buffer.kf', word: 'write', args: Array.from({length: 256}, (_, i) => i) },
    cells: { source: 'tests/fixtures/direct-storage.kf', word: 'alias', args: [1, 0, -1, 0] },
    output: { source: 'tests/fixtures/output.kf', word: 'scalar', args: [65, 233, 8364, 128578, 0, 65279, 1114111, 10] },
};

export function table(name) {
    const { args } = programs[name];
    if (!args) return inputs(name);
    assert.equal(args.length & (args.length - 1), 0);
    const expected = {
        branch: [0, 25, -20, 33, 0, -33, 100, -100],
        cells: [-2, 10, -1, 11],
    }[name] ?? args;
    return { pairs: args.map(n => [n]), expected };
}

function checkBytes(e, scalar) {
    const ptr = e.__kf_output_ptr(), length = e.__kf_output_len();
    const expected = scalar === null ? new Uint8Array() : new TextEncoder().encode(String.fromCodePoint(scalar));
    assert.equal(length, expected.length);
    assert.ok(length ? ptr > 0 : ptr === 0, 'invalid output pointer');
    assert.deepEqual(new Uint8Array(e.memory.buffer, ptr, length), expected);
}

export function checkExports(name, e) {
    const { pairs, expected } = table(name);
    const fn = e[programs[name].word];
    assert.equal(fn.length, pairs[0].length);
    const answers = pairs.map(args => {
        const result = fn(...args);
        if (name === 'output') checkBytes(e, args[0]);
        return result;
    });
    verify(answers, pairs, expected);
    assert.throws(() => verify(answers.map(() => answers[0]), pairs, expected), /mismatch/);

    const trap = f => assert.throws(f, WebAssembly.RuntimeError);
    switch (name) {
        case 'numbers':
            trap(() => fn(7, 0));
            assert.equal(fn(-7, 2), 2);
            break;
        case 'buffer':
            trap(() => fn(-1));
            trap(() => fn(256));
            assert.equal(fn(42), 42);
            break;
        case 'cells':
            assert.equal(e.value(), -89);
            trap(() => e.move());
            assert.equal(e.size(), 2);
            assert.equal(e.remove(), 0);
            assert.equal(e.value(), -89);
            assert.equal(fn(1), 0);
            break;
        case 'output':
            trap(() => fn(0xd800));
            checkBytes(e, null);
            assert.equal(fn(233), 233);
            checkBytes(e, 233);
            break;
    }
}

// The first call and each batch start on A. Only the input index restarts.
export function checkBatch(name, e, results, prior) {
    const { pairs, expected } = table(name);
    if (name === 'cells') {
        const counters = [-3 + Math.ceil(prior / 2), 9 + Math.floor(prior / 2)];
        for (let i = 0; i < results.length; i++) {
            const want = ++counters[i % 2];
            if (results[i] !== want)
                assert.fail('cell mismatch at call ' + (prior + i + 1) + ', got ' + results[i] + ', want ' + want);
        }
        assert.equal(e.value(), 100 * counters[0] + counters[1]);
    } else {
        verify(results, pairs, expected);
        if (name === 'output') checkBytes(e, expected[(results.length - 1) % expected.length]);
    }
}

export function measureUnary(bytes, name) {
    const { word, args } = programs[name];
    const values = Int32Array.from(args);
    const [module, compile] = timed(() => new WebAssembly.Module(bytes));
    const [instance, instantiate] = timed(() => new WebAssembly.Instance(module));
    const fn = instance.exports[word];
    const [first, firstCall] = timed(() => fn(values[0]));
    checkBatch(name, instance.exports, [first], 0);
    const results = new Int32Array(settings.calls);
    function batch(n, prior) {
        const [, elapsed] = timed(() => {
            for (let i = 0; i < n; i++)
                results[i] = fn(values[i & (values.length - 1)]);
        });
        checkBatch(name, instance.exports, results.subarray(0, n), prior);
        return elapsed;
    }
    batch(settings.warmup, 1);
    return { compile, instantiate, firstCall, batch: batch(settings.calls, 1 + settings.warmup) };
}
