import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { estimates, hash } from './protocol.mjs';
import { checkBatch, checkExports, programs, table } from './workloads.mjs';
import { compare, inputs, verify } from './measure.mjs';

test('independent values cover negative, truncated and wrapped results', () => {
    const math = inputs('math'), numbers = inputs('numbers');
    assert.deepEqual([...math.expected.slice(0, 6)], [49, 64, 25, 25, 1, 0]);
    assert.deepEqual([...numbers.expected.slice(0, 6)], [3, -1, 2, 4, -2147483648, -2147483647]);
    assert.throws(() => verify([49, 49], math.pairs, math.expected), /mismatch/);
    assert.throws(() => verify([3, -1, -2], numbers.pairs, numbers.expected), /mismatch/);
});

test('a small gap or overlapping ranges do not clear the decision rule', () => {
    assert.equal(compare([99, 100, 101], [79, 80, 81]).clear, true);
    assert.equal(compare([99, 100, 101], [80, 81, 82]).clear, false);
    assert.equal(compare([99, 100, 101], [50, 70, 99]).clear, false);
});

test('the original programs and all six input tables discriminate against constants', () => {
    const baseline = JSON.parse(readFileSync('docs/evaluations/phase-15-comparison.json'));
    for (const [name, digest] of Object.entries(baseline.sources))
        assert.equal(hash(readFileSync(programs[name].source)), digest);
    for (const name of Object.keys(programs)) {
        const { pairs, expected } = table(name);
        assert.equal(pairs.length, expected.length);
        assert.throws(() => verify(pairs.map(() => expected[0]), pairs, expected), /mismatch/);
    }
    assert.throws(() => checkExports('branch', { share: x => x ? Math.abs(100 / x) : 0 }), /mismatch at -5/);
});

test('input index resets, committed cells survive and both values matter', () => {
    checkBatch('cells', { value: () => -191 }, [-2], 0);
    checkBatch('cells', { value: () => 11 }, [-1, 10, 0, 11], 1);
    assert.throws(() => checkBatch('cells', {}, [-2, 10], 1), /cell mismatch at call 2/);
    assert.throws(() => checkBatch('cells', { value: () => -191 }, [-1, 10], 1), assert.AssertionError);
});

test('an unchanged return value cannot hide a bad published byte', () => {
    const e = { memory: new WebAssembly.Memory({initial: 1}), __kf_output_ptr: () => 1, __kf_output_len: () => 1 };
    const bytes = new Uint8Array(e.memory.buffer);
    bytes[1] = 65;
    checkBatch('output', e, [65], 0);
    bytes[1] = 66;
    assert.throws(() => checkBatch('output', e, [65], 0), assert.AssertionError);
});

test('sum clocks within a sample before summarizing the paired runs', () => {
    const results = [[1, 9], [5, 1], [9, 2]].map(([cold, compile]) =>
        estimates({ cold, warm: 1, compile, instantiate: 1, firstCall: 1 }));
    const totals = results.map(r => r.coldResult);
    assert.deepEqual(totals, [12, 8, 13]);
    assert.equal(compare(totals, totals).median, 12);
    assert.notEqual(compare(totals, totals).median, 5 + 2 + 1 + 1);
    assert.equal(results[0].warmResult, 12);
});
