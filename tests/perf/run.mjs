// Run from the repository root after cargo build --locked --release.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { arch, cpus, platform, release, tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { compare, inputs, measure, settings, timed, workloads } from './measure.mjs';

const [script, mode, arg, file] = process.argv.slice(1);
const cli = resolve(process.env.KFORTH ?? ('target/release/kforth' + (platform() === 'win32' ? '.exe' : '')));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const run = (exe, args, opts) => execFileSync(exe, args, { encoding: 'utf8', ...opts }).trim();

function build(cwd, name, source, target) {
    const command = () => run(cli, ['build', source, '--target', target], { cwd });
    const [path, cold] = timed(command);
    const artifact = resolve(cwd, path);
    const bytes = readFileSync(artifact);
    const [again, warm] = timed(command);
    assert.equal(again, path);
    assert.deepEqual(readFileSync(artifact), bytes);
    const calls = JSON.parse(run(process.execPath, [script, '--measure', name, artifact]));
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

function benchmark(targets) {
    const result = {
        units: 'ns', settings, targets, revision: run('git', ['rev-parse', 'HEAD']),
        os: [platform(), release(), arch()], cpu: cpus()[0].model,
        rust: run('rustc', ['-Vv']), cargo: run('cargo', ['-V']), node: process.version,
        v8: process.versions.v8, profile: 'release', cli: run(cli, ['--version']),
        cliSha256: hash(readFileSync(cli)), flags: process.env.RUSTFLAGS ?? '',
        sources: {}, samples: [],
    };
    for (const name of Object.keys(workloads)) {
        const source = resolve('examples', name + '.kf');
        result.sources[name] = hash(readFileSync(source));
        for (let round = 0; round < settings.rounds; round++) {
            const sample = { name, round, builds: [], repl: settings.repl.map(n => repl(name, source, n)) };
            for (const target of round % 2 ? [...targets].reverse() : targets) {
                const cwd = mkdtempSync(join(tmpdir(), 'kforth-perf-'));
                try {
                    sample.builds.push(build(cwd, name, source, target));
                } finally {
                    rmSync(cwd, { recursive: true, force: true });
                }
            }
            result.samples.push(sample);
        }
    }
    // One line per sample keeps the raw data reviewable.
    console.log(JSON.stringify(result).replaceAll('{"name":', '\n{"name":'));
}

function report(data) {
    for (const name of Object.keys(data.sources)) {
        const rows = data.samples.filter(row => row.name === name);
        assert.equal(rows.length, data.settings.rounds);
        const groups = data.targets.map(t => rows.map(r => r.builds.find(b => b.target === t)));
        console.log(name, 'median [min, max] in ns or bytes', ...data.targets);
        function show(key, sets) {
            const values = sets.map(xs => {
                assert(xs.every(x => Number.isFinite(x) && x >= 0));
                const { median, min, max } = compare(xs, xs);
                return median + ' [' + min + ', ' + max + ']';
            });
            const clear = sets.length === 2 && compare(...sets).clear;
            console.log(key, ...values, clear ? '*' : '');
        }
        for (const key of ['cold', 'warm', 'bytes', 'compile', 'instantiate', 'firstCall', 'batch'])
            show(key, groups.map(rows => rows.map(r => r[key])));
        data.settings.repl.forEach((n, i) => show('repl-' + n, [rows.map(r => r.repl[i])]));
    }
}

switch (mode) {
    case '--measure': console.log(JSON.stringify(measure(readFileSync(file), arg))); break;
    case '--baseline': benchmark(['wasm']); break;
    case '--compare': benchmark(['wasm', 'wasm-direct']); break;
    case '--report': report(JSON.parse(readFileSync(arg))); break;
    default: throw Error('Use --baseline, --compare, or --report FILE');
}
