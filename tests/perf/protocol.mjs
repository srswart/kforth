import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { settings, workloads } from './measure.mjs';
import { programs, table } from './workloads.mjs';

export const hash = bytes => createHash('sha256').update(bytes).digest('hex');
export const protocol = 'phase-16';
export const targets = ['wasm', 'wasm-direct'];
export const stages = ['cold', 'warm', 'bytes', 'compile', 'instantiate', 'firstCall', 'batch'];

export function inputDigest(name) {
    const { pairs, expected } = table(name);
    return hash(JSON.stringify([pairs, [...expected]]));
}

// Sum matched clocks before taking the median, so correlations survive.
export function estimates(build) {
    const startup = build.compile + build.instantiate + build.firstCall;
    return { ...build, startup, coldResult: build.cold + startup, warmResult: build.warm + startup };
}

export function validateRun(data) {
    assert.equal(data.protocol, protocol);
    assert.equal(data.units, 'ns');
    assert.deepEqual(data.targets, targets);
    assert.deepEqual(data.settings, settings);
    assert.equal(data.profile, 'release');
    assert.equal(data.flags, '');
    assert.match(data.revision, /^[0-9a-f]{40}$/);
    const digest = /^[0-9a-f]{64}$/;
    assert.match(data.cliSha256, digest);
    const names = Object.keys(programs);
    assert.deepEqual(Object.keys(data.sources), names);
    assert.equal(data.samples.length, names.length * settings.rounds);
    let index = 0;
    for (const name of names) {
        const gate = data.preflight[name];
        assert.match(data.sources[name], digest);
        assert.equal(gate.inputs, inputDigest(name));
        assert.equal(gate.word, programs[name].word);
        for (const target of targets) {
            assert.match(gate[target].sha256, digest);
            assert.equal(gate[target].constantRejected, true);
            assert.equal(gate[target].verified, table(name).pairs.length);
        }
        for (let round = 0; round < settings.rounds; round++) {
            const sample = data.samples[index++];
            assert.equal(sample.name, name);
            assert.equal(sample.round, round);
            const order = round % 2 ? [...targets].reverse() : targets;
            assert.deepEqual(sample.builds.map(b => b.target), order);
            assert.equal(sample.repl.length, name in workloads ? settings.repl.length : 0);
            for (const ns of sample.repl) assert.ok(Number.isSafeInteger(ns) && ns > 0);
            for (const build of sample.builds) {
                assert.equal(build.sha256, gate[build.target].sha256);
                assert.equal(build.bytes, gate[build.target].bytes);
                assert.equal(build.verified, 1 + settings.warmup + settings.calls);
                for (const key of stages)
                    assert.ok(Number.isSafeInteger(build[key]) && build[key] > 0, name + ' invalid ' + key);
            }
        }
    }
}
