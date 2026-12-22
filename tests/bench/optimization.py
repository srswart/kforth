#!/usr/bin/env python3
"""Compare exact native command observations and inspect linked shift instructions."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
CLI = Path(os.getenv("KFORTH", ROOT / "target/release/kforth")).resolve()


def qualify(target, work):
    src = work / "main.kf"
    def build(level, flags):
        cmd = [CLI, "build", src, "--target", target, "--opt="+str(level), *flags]
        return Path(subprocess.check_output(cmd,cwd=work,text=True).strip())

    rows = []
    def compare(name, code, expected, limits=(None,), flags=()):
        src.write_text(code)
        for n in limits:
            observations = []
            artifacts = []
            for level in (0,1):
                exe = build(level,[*flags,*([] if n is None else ["--steps="+str(n)])])
                artifacts.append(exe)
                p = subprocess.run([exe],capture_output=True,text=True,timeout=15)
                observations.append((p.returncode,p.stdout,p.stderr))
            assert artifacts[0]!=artifacts[1] and observations[0]==observations[1], (name,n,observations)
            rc,out,err = observations[0]
            if n is None or n == limits[-1]:
                if isinstance(expected,int):
                    assert (rc,out,err)==(0,f"{expected}\n",""), (name,n,observations)
                else:
                    assert rc and not out and expected in err, (name,n,observations)
            else:
                assert rc and not out and "instruction budget exceeded" in err, (name,n,observations)
            rows.append(dict(case=name,steps=n,exit=rc,stdout=out,stderr=err))

    for n in [-1,0,13,31,32]:
        body=f": main ( -- i32 ) 1 {n} lshift ;"
        result = (1<<n) if 0<=n<31 else -2147483648 if n==31 else f"byte {body.index('lshift')}: shift count"
        compare("shift "+str(n),body,result)
    for body,result in [("-2147483648 -1 /",-2147483648), ("-7 4 3 */",-9),
                        ("2147483647 1 +",-2147483648),("3 7 swap -",4),
                        ("3 >r 7 r> -",4),("3 7 swap - drop 42",42)]:
        compare(body,": main ( -- i32 ) "+body+" ;",result)
    body=": main ( -- i32 ) 1 0 / drop 42 ;"
    compare("discarded trap",body,f"byte {body.index('/')}: division by zero")
    for flag in [0,1]:
        body=f": two ( -- i32 ) 2 ; : choose ( i32 -- i32 ) IF two ELSE 9 THEN ; : main ( -- i32 ) {flag} choose ;"
        compare("branch "+str(flag),body,2 if flag else 9,range(7 if flag else 6))
    compare("nested hidden depth",(ROOT/"tests/fixtures/direct-depth.kf").read_text(),12)
    body=": guarded ( n i32 -- i32 ) requires{ n 0> } ; : middle ( i32 -- i32 ) guarded ; : main ( -- i32 ) 0 middle ;"
    compare("contract through two calls",body,"called at byte",flags=["--contracts=trap"])

    snippets = {}
    for name in ("xorshift","dynamic"):
        src.write_text((ROOT/"bench/kf/xorshift.kf").read_text() if name=="xorshift" else
                       "13 variable count\n: main ( -- i32 ) 1 count @ lshift ;")
        exe=build(1,[])
        command=["otool","-tvV",exe] if target=="arm64-macos-direct" else ["objdump","-d",exe]
        listing=subprocess.check_output(command,text=True)
        # words.s precedes entry.c and context.c in the public link command.
        segment=re.split(r"(?m)^.*(?:<_?kf_entry_v1>:|^_kf_entry_v1:)$",listing,maxsplit=1)[1]
        segment=re.split(r"(?m)^(?:[a-f0-9]+ <|_)(?:main|kf_context_init|kf_bad_shift)[^\n]*:$",segment,maxsplit=1)[0]
        guard=[line for line in segment.splitlines() if re.search(r"\b(?:bl|callq?)\s.*kf_bad_shift",line)]
        shifts=[line for line in segment.splitlines() if re.search(r"\b(?:lsl|lsr)\s+w9,\s*w9,\s*#|\b(?:shl|shr)\s+\$0x",line)]
        assert bool(guard)==(name=="dynamic"),(name,guard[:3])
        if name=="xorshift": assert len(shifts)>=3, shifts
        snippets[name]=dict(shift=shifts[:6],guard=guard[:2])
    return dict(target=target,commands=rows,disassembly=snippets)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("target")
    p.add_argument("--json",type=Path,required=True)
    args=p.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        result=qualify(args.target,Path(temp))
    args.json.write_text(json.dumps(result,indent=2)+"\n")
