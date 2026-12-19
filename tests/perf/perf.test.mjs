import test from 'node:test';
import assert from 'node:assert/strict';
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
