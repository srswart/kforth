"""Exercise compiler/linker failure and process races only inside a temporary build tree."""
import argparse
import hashlib
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from delivery import ARM, ROOT, digest, inspect
from native_host import LINUX


def wait_file(path, child=None):
    deadline = time.monotonic() + 30
    while not path.is_file():
        if time.monotonic() > deadline or (child and child.poll() is not None):
            raise RuntimeError(f"timed out waiting for {path.name}")
        time.sleep(0.01)


def harness():
    runner=os.environ.get("KF_NATIVE_BIN_TEST")
    if not runner:
        raw = subprocess.check_output(["cargo", "test", "--locked", "--bin", "kforth", "--no-run",
                                      "--message-format=json"], cwd=ROOT, text=True)
        runner, = [e["executable"] for e in map(json.loads, raw.splitlines())
                   if e.get("target", {}).get("name") == "kforth" and e.get("executable")]
    module="linux_direct" if LINUX else "arm64_macos"
    return [runner,"--ignored","--exact",f"driver::build::{module}::publication::link_fixture","--nocapture"]


def qualify(cli, work):
    test = harness()
    env = dict(os.environ, KF_LINK_TEST_DIR=str(work))
    abi=[arg.replace("::link_fixture","::abi_fixture") for arg in test]
    subprocess.run(abi,cwd=work,env=dict(env,KF_ABI_DIR=str(work/"abi")),check=True,capture_output=True)
    exe=work/"abi/program"
    assert subprocess.run([exe]).returncode==0
    assert subprocess.run([exe,"wrong-status"]).returncode==1
    main = work / "main.kf"
    final = work / "published/program"
    success = work / "success"

    def build(n, **env_additions):
        success.unlink(missing_ok=True)
        main.write_text(f": main ( -- i32 ) {n} ;\n")
        return subprocess.run(test, cwd=work, env=dict(env, **env_additions), capture_output=True, timeout=60)

    def expect(n):
        p = subprocess.run([final], capture_output=True, timeout=10)
        assert (p.returncode, p.stdout, p.stderr) == (0, f"{n}\n".encode(), b""), p
        return digest(final)

    assert build(11).returncode == 0 and Path(success.read_text()) == final
    previous = expect(11)
    failures = {}
    controls = [
        ("missing_tool", {"KF_TEST_XCRUN": str(work / "absent")}, b"cannot start"),
        ("incompatible_archive", {"KF_TEST_OLD_ABI": "1"}, b"kf_linux_runtime_abi_v2" if LINUX else b"_kf_arm64_runtime_abi_v2")]
    if LINUX:
        foreign=work/"foreign.a"
        if os.getenv("KF_FOREIGN_ARCHIVE"):
            foreign=Path(os.environ["KF_FOREIGN_ARCHIVE"])
        else:
            triple="x86_64" if ARM.startswith("arm64") else "aarch64"
            subprocess.run(["clang","-target",triple+"-linux-gnu","-x","c","-c","-","-o",work/"foreign.o"],
                           input=b"void kf_linux_runtime_abi_v2(void){}",check=True)
            subprocess.run(["ar","rcs",foreign,work/"foreign.o"],check=True)
        controls.append(("wrong_machine",{"KF_TEST_ARCHIVE":str(foreign)},b"link failed"))
    for name, options, needle in controls:
        r = build(99, **options)
        assert r.returncode and needle in r.stderr and not success.exists() and expect(11) == previous, r
        if name == "wrong_machine":
            assert any(reason in r.stderr.lower() for reason in
                       (b"wrong format", b"incompatible", b"generic elf", b"wrong elf")), r.stderr
        assert not list(final.parent.glob(".link-*"))
        failures[name] = dict(harness_exit=r.returncode, expected_diagnostic=needle.decode(),
                              returned_path=False, after_sha256=digest(final))

    # Pause only our test launcher. The real SDK lookup and the delayed clang link still run.
    wrapper = work / "delayed tool"
    wrapper.write_text('''#!/bin/sh
for arg do
    if [ "$arg" = "--show-sdk-path" ]; then exec /usr/bin/xcrun "$@"; fi
done
pwd > "$KF_LINK_TEST_DIR/stage"
touch "$KF_LINK_TEST_DIR/ready"
i=0
while [ ! -e "$KF_LINK_TEST_DIR/release" ]; do
    i=$((i+1)); [ "$i" -lt 600 ] || exit 2
    sleep 0.05
done
/usr/bin/xcrun "$@"
status=$?
echo "$status" > "$KF_LINK_TEST_DIR/linker-exit.tmp"
mv "$KF_LINK_TEST_DIR/linker-exit.tmp" "$KF_LINK_TEST_DIR/linker-exit"
exit "$status"
''')
    if LINUX:
        wrapper.write_text(wrapper.read_text().replace('/usr/bin/xcrun "$@"', '/usr/bin/cc "$@"'))
    wrapper.chmod(0o755)
    main.write_text(": main ( -- i32 ) 33 ;")
    with (work / "paused.log").open("wb") as log:
        child = subprocess.Popen(test, cwd=work, env=dict(env, KF_TEST_XCRUN=str(wrapper)),
                                 stdout=log, stderr=subprocess.STDOUT)
        try:
            wait_file(work / "ready", child)
            child.kill()
            killed = child.wait(timeout=5)
            assert killed < 0 and not success.exists() and expect(11) == previous
            assert build(22).returncode == 0 and Path(success.read_text()) == final
            replacement = expect(22)
        finally:
            (work / "release").touch()
            if child.poll() is None:
                child.kill()
                child.wait(timeout=5)
    wait_file(work / "linker-exit")
    abandoned = Path((work / "stage").read_text().strip()) / "program.pending"
    assert (work / "linker-exit").read_text().strip() == "0"
    assert subprocess.check_output([abandoned]) == b"33\n"
    assert expect(22) == replacement != previous

    # Contract modes share a source but publish into separate cache directories.
    main.write_text(": main ( -- r i32 ) ensures{ r 0= } 42 ;")
    opt = ["--opt="+os.environ["KF_TEST_OPT"]] if "KF_TEST_OPT" in os.environ else []
    def command(mode, **options):
        return subprocess.run([cli, "build", main, "--target", ARM, f"--contracts={mode}", *opt], cwd=work,
                              env=dict(env, **options), capture_output=True, timeout=90)
    paths = {}
    identities = {}
    for mode in ("off", "trap"):
        r = command(mode)
        assert (r.returncode, r.stderr) == (0, b"")
        paths[mode] = Path(os.fsdecode(r.stdout.strip()))
        identities[mode] = digest(paths[mode])
    assert paths["off"] != paths["trap"] and identities["off"] != identities["trap"]
    failed = command("off", **({"PATH":""} if LINUX else {"DEVELOPER_DIR":str(work / "missing SDK")}))
    last_good = identities["off"]
    assert failed.returncode and not failed.stdout and failed.stderr and digest(paths["off"]) == last_good
    images = {mode: {} for mode in paths}
    def observe(path, snapshots):
        data = path.read_bytes()
        snapshots.setdefault(hashlib.sha256(data).hexdigest(), data)
    with ThreadPoolExecutor(max_workers=4) as pool:
        builds = {pool.submit(command, mode): mode for mode in ["off","trap"] * 4}
        while not all(f.done() for f in builds):
            for mode,path in paths.items():
                observe(path, images[mode])
            time.sleep(0.003)
        for future,mode in builds.items():
            r = future.result()
            assert r.returncode == 0 and r.stdout.strip() == os.fsencode(paths[mode]) and not r.stderr
    observed = {}
    for mode,path in paths.items():
        observe(path,images[mode])
        for identity,data in images[mode].items():
            sample = work / identity
            sample.write_bytes(data)
            sample.chmod(0o755)
            inspect(sample, work, env)
            p = subprocess.run([sample], capture_output=True, timeout=10)
            if mode == "off":
                assert (p.returncode, p.stdout, p.stderr) == (0, b"42\n", b""), p
            else:
                assert p.returncode == 101 and not p.stdout and b"postcondition failed" in p.stderr, p
            observed[identity] = mode
    return dict(previous_sha256=previous, failures=failures, killed_compiler_status=killed,
                abandoned_linker_status=0, abandoned_result=33, installed_result=22,
                replacement_sha256=replacement, after_orphan_sha256=digest(final),
                **({"public_missing_toolchain" if LINUX else "public_missing_sdk": dict(exit=failed.returncode, stdout=failed.stdout.decode(),
                                        stderr_present=bool(failed.stderr), before_and_after=last_good)}),
                concurrent_builds=len(builds), complete_identities=identities, observed=observed,
                inspection=inspect(paths["off"], work, env))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compiler", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        print(json.dumps(qualify(args.compiler.resolve(), Path(tmp).resolve()), indent=2))
