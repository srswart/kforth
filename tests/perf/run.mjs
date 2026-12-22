// Run from the repository root after cargo build --locked --release.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { arch, cpus, platform, release, tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { compare, inputs, instantiate, measure, settings, timed, workloads } from './measure.mjs';
import { estimates, hash, inputDigest, protocol, stages, targets, validateRun } from './protocol.mjs';
import { checkExports, measureUnary, programs, table } from './workloads.mjs';

const [script, mode, arg, file] = process.argv.slice(1);
const cli = resolve(process.env.KFORTH ?? ('target/release/kforth' + (platform() === 'win32' ? '.exe' : '')));
const run = (exe, args, opts) => execFileSync(exe, args, { encoding: 'utf8', ...opts }).trim();

function inFreshDirectory(action) {
    const cwd = mkdtempSync(join(tmpdir(), 'kforth-perf-'));
    try {
        return action(cwd);
    } finally {
        rmSync(cwd, { recursive: true, force: true });
    }
}

function preflight(name, source) {
    const gate = { word: programs[name].word, inputs: inputDigest(name) };
    for (const target of targets) {
        gate[target] = inFreshDirectory(cwd => {
            const path = run(cli, ['build', source, '--target', target], { cwd });
            const bytes = readFileSync(resolve(cwd, path));
            const module = new WebAssembly.Module(bytes);
            assert.deepEqual(WebAssembly.Module.imports(module), []);
            checkExports(name, instantiate(module).exports);
            return { sha256: hash(bytes), bytes: bytes.length, verified: table(name).pairs.length, constantRejected: true };
        });
    }
    return gate;
}

function build(cwd, name, source, target, gate) {
    const command = () => run(cli, ['build', source, '--target', target], { cwd });
    const [path, cold] = timed(command);
    const artifact = resolve(cwd, path);
    const bytes = readFileSync(artifact);
    const [again, warm] = timed(command);
    assert.equal(again, path);
    assert.deepEqual(readFileSync(artifact), bytes);
    if (gate) assert.equal(hash(bytes), gate[target].sha256, name + ' changed after preflight');
    const calls = JSON.parse(run(process.execPath, [script, '--measure', name, artifact]));
    if (gate) calls.verified = 1 + settings.warmup + settings.calls;
    return { target, bytes: bytes.length, sha256: hash(bytes), cold, warm, ...calls };
}

function repl(name, source, count) {
    // These two fixed example files have only full-line backslash comments.
    const definitions = readFileSync(source, 'utf8').replace(/^\\.*$/gm, '').replace(/\r?\n/g, ' ');
    const { pairs, expected } = inputs(name);
    const lines = [definitions], answers = ['ok'];
    for (let i = 0; i < count; i++) {
        lines.push(pairs[i].join(' ') + ' ' + workloads[name], 'drop');
        answers.push('[ ' + expected[i] + ' ]', '[ ]');
    }
    const input = lines.join('\n') + '\n';
    const [output, ns] = timed(() => run(cli, ['repl'], { input }));
    assert.deepEqual(output.split(/\r?\n/), answers);
    return ns;
}

function benchmark(targets, full = false) {
    const result = {
        units: 'ns', settings, targets, revision: run('git', ['rev-parse', 'HEAD']),
        os: [platform(), release(), arch()], cpu: cpus()[0].model,
        rust: run('rustc', ['-Vv']), cargo: run('cargo', ['-V']), node: process.version,
        v8: process.versions.v8, profile: 'release', cli: run(cli, ['--version']),
        cliSha256: hash(readFileSync(cli)), flags: process.env.RUSTFLAGS ?? '',
        sources: {}, samples: [],
    };
    const names = Object.keys(full ? programs : workloads);
    if (full) {
        assert.equal(run('git', ['status', '--porcelain', '--untracked-files=no']), '', 'commit changes before timing');
        for (const key of ['RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'NODE_OPTIONS'])
            assert.ok(!process.env[key], 'unset ' + key);
        result.protocol = protocol;
        result.cache = 'Installed toolchain, fresh directory per pair of cold and warm builds, OS caches retained';
        result.preflight = {};
    }
    for (const name of names) {
        const source = resolve(programs[name].source);
        result.sources[name] = hash(readFileSync(source));
        if (full) result.preflight[name] = preflight(name, source);
    }
    for (const name of names) {
        const source = resolve(programs[name].source);
        for (let round = 0; round < settings.rounds; round++) {
            const sample = { name, round, builds: [], repl: [] };
            if (name in workloads) sample.repl = settings.repl.map(n => repl(name, source, n));
            for (const target of round % 2 ? [...targets].reverse() : targets) {
                sample.builds.push(inFreshDirectory(cwd => build(cwd, name, source, target, result.preflight?.[name])));
            }
            result.samples.push(sample);
        }
        assert.equal(hash(readFileSync(source)), result.sources[name]);
    }
    if (full) {
        assert.equal(hash(readFileSync(cli)), result.cliSha256);
        assert.equal(run('git', ['rev-parse', 'HEAD']), result.revision);
        validateRun(result);
    }
    // One line per sample keeps the raw data reviewable.
    console.log(JSON.stringify(result).replaceAll('{"name":', '\n{"name":'));
}

function report(data) {
    const full = data.protocol !== undefined || data.preflight !== undefined ||
        Object.keys(data.sources).some(name => !(name in workloads));
    if (full) validateRun(data);
    for (const name of Object.keys(data.sources)) {
        const rows = data.samples.filter(row => row.name === name);
        assert.equal(rows.length, data.settings.rounds);
        const groups = data.targets.map(t => rows.map(r => estimates(r.builds.find(b => b.target === t))));
        console.log(name, 'median [min, max] in ns or bytes', ...data.targets);
        function show(key, sets) {
            const values = sets.map(xs => {
                assert(xs.every(x => Number.isFinite(x) && x >= 0));
                const { median, min, max } = compare(xs, xs);
                return median + ' [' + min + ', ' + max + ']';
            });
            const clear = sets.length === 2 && (!full || key !== 'bytes') && compare(...sets).clear;
            console.log(key, ...values, clear ? '*' : '');
        }
        for (const key of full ? [...stages, 'startup', 'coldResult', 'warmResult'] : stages)
            show(key, groups.map(rows => rows.map(r => r[key])));
        if (name in workloads) data.settings.repl.forEach((n, i) => show('repl-' + n, [rows.map(r => r.repl[i])]));
    }
}

switch (mode) {
    case '--measure': {
        const runCalls = arg in workloads ? measure : measureUnary;
        console.log(JSON.stringify(runCalls(readFileSync(file), arg)));
        break;
    }
    case '--full': benchmark(targets, true); break;
    case '--baseline': benchmark(['wasm']); break;
    case '--compare': benchmark(targets); break;
    case '--report': report(JSON.parse(readFileSync(arg))); break;
    default: throw Error('Use --baseline, --compare, --full, or --report FILE');
}
