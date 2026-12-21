"""Exercise the ARM test dictionary with the same stateful calls used by the browser gate."""
import io
import json
import os
from pathlib import Path
import subprocess

import hosts
from native_host import LINUX, lib_test

# The pending write and output must disappear if the checked word fails.
CONTRACT_PROGRAM = """7 variable saved
: write ( x i32 -- r i32 ) requires{ x 0> } ensures{ r x > } dup saved ! 65 emit 1 max ;
export : call ( i32 -- i32 ) ' write execute ;
export : read ( -- i32 ) saved @ ;
"""


def observe(exe, names, calls, workers, first=None, trace=None):
    lines = [" ".join(map(str, [names.index(name), len(args), *args])) for name, args, *_ in calls]
    env = dict(os.environ, KFORTH_WORKERS=str(workers))
    if trace:
        env["KF_PARITY_TRACE"] = str(trace)
    if first is not None:
        env["KF_PARITY_FIRST"] = str(first)
    p = subprocess.run([exe], input=("\n".join(lines) + "\n").encode(), env=env,
                       capture_output=True, timeout=40, check=True)
    stream = io.BytesIO(p.stdout)
    for name, args, answer, *output in calls:
        header = stream.readline().decode().split()
        want = str(answer) if answer is not None else "void"
        assert len(header) == 2 and header[0] == want, (name, args, want, header)
        text = stream.read(int(header[1])).decode()
        assert text == (output[0] if output else ""), (name, args, repr(text))
    assert not stream.read()
    if first is not None:
        assert p.stderr.decode().splitlines() == [f"completed {first}", f"completed {30-first}"]
    else:
        assert not p.stderr, p.stderr


def check_exports(work, cases, full, matrix):
    runtime = hosts.ROOT / "src/backend/arm64_macos"
    here = Path(__file__).resolve().parent
    plans = []
    traces = []
    for source, _, base in cases:
        calls = hosts.browser_calls(source, "wasm", base)
        names = sorted({row[0] for row in calls})
        plans.append((source, list(map(str, hosts.library_files(source))), names, False))
        traces.append(calls)
    if full:
        path = work / "contract-export.kf"
        path.write_text(CONTRACT_PROGRAM)
        for trap in (True, False):
            plans.append((str(path), [], ["call", "read"], trap))
            traces.append([("read", [], 7), ("call", [3], "trap"), ("read", [], 7),
                           ("call", [0], "trap"), ("read", [], 7)] if trap else
                          [("read", [], 7), ("call", [3], 3, "A"), ("read", [], 3)])
    (work / "cases.json").write_text(json.dumps(plans))
    subprocess.run(lib_test("write_portable_test_dictionaries"), env=dict(os.environ, KF_PARITY_DIR=str(work)),
                   cwd=hosts.ROOT, check=True)
    cc = ["/usr/bin/xcrun", "--sdk", "macosx", "clang", "-arch", "arm64", "-mmacosx-version-min=13.0",
          "-std=c11", "-I", str(runtime)]
    flags = ["-Wl,-dead_strip"]
    if LINUX:
        cc = ["/usr/bin/cc","-std=c11","-I",str(runtime)]
        flags = ["-pthread","-ldl","-lm","-Wl,-z,noexecstack"]
    for src, obj, options in [(runtime / "context.c", "context.o", ["-Dkf_run_worker=kf_real_worker"]),
                              (here / "exports.c", "exports.o", []), (here / "order.c", "order.o", [])]:
        subprocess.run([*cc, *options, "-c", src, "-o", obj], cwd=work, check=True)
    words = json.loads((work / "words.json").read_text())
    witnesses = {}
    for n, ((source, _, names, contracts), calls) in enumerate(zip(plans, traces)):
        exe = work / "exports"
        subprocess.run([*cc, f"{n}.s", "context.o", "exports.o", "order.o", "runtime.a",
                        *flags, "-o", exe], cwd=work, check=True)
        for workers in (0, 2):
            observe(exe, names, calls, workers)
        if source == "tests/fixtures/direct-tasks.kf":
            for first in (10, 20):
                observe(exe, names, [("difference", [], -300)], 2, first)
        print(f"PASS native-direct exported calls {source} {len(calls)} at 0 and 2 workers", flush=True)

        if n >= len(cases):
            print(f"PASS ARM retained contract state, trap mode {contracts}")
            continue
        subprocess.run([*cc, f"{n}-trace.s", "context.o", "exports.o", "order.o", "runtime.a",
                        *flags, "-o", exe], cwd=work, check=True)
        trace = work / "hits"
        observe(exe, names, calls, 0, trace=trace)
        hits = trace.read_bytes()
        assert len(hits) == len(words) * len(calls)
        for i, (name, args, answer, *_) in enumerate(calls):
            for word, seen in zip(words, hits[i*len(words):(i+1)*len(words)]):
                if seen:
                    witnesses.setdefault(word, (source, name, args, answer))
    if full:
        hosts.require_exact("executed portable vocabulary", set(words), witnesses.keys())
        lines = ["# Executed ARM64 vocabulary", "",
                 "Each row gives the first observed call that reached the checked spelling and passed "
                 "its independent result, trap and output oracle. Calls run in fixture order on a persistent store.", "",
                 "| Word | Fixture | Call | Expected result |", "| --- | --- | --- | --- |"]
        for word in sorted(witnesses):
            source, name, args, answer = witnesses[word]
            call = " ".join(map(str, [*args, name]))
            lines.append(f"| `{word}` | [{Path(source).name}](../../{source}) | `{call}` | "
                         f"`{'void' if answer is None else answer}` |")
        table = "\n".join(lines) + "\n"
        if matrix:
            matrix.write_text(table)
        else:
            assert table == (hosts.ROOT / "docs/evaluations/arm64-vocabulary.md").read_text(), "stale ARM vocabulary table"
        print(f"PASS {len(witnesses)} executed portable spellings")
