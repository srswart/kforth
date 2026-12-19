"""Prepare a private trial, collect fresh completions, or replay without a model."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path

from score import CODE, HERE, MODULE, InvalidRun, Limit, Sandbox, check_definition, controls, score, validate

SKILLS = ("trace", "diagnose", "repair", "write")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def encode(obj):
    return (json.dumps(obj, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode()


def hashes(directory):
    files = [directory / "kforth.wasm", HERE / "controls.json", HERE / "score.py", HERE / "trial.py",
             HERE / "model.py", HERE / "protocol.json", directory / "tasks.json",
             HERE.parents[1] / "docs/learning/practice.jsonl"]
    return {f.name: digest(f.read_bytes()) for f in files}


def question(task, protocol):
    # Only these fields can enter a model request. Do not interpolate the whole record.
    text = task["prompt"]
    if task["skill"] in CODE:
        text += f"\nRequired definition: : {task['word']} ( {task['effect']} ) ... ;"
    if "source" in task:
        text += "\nkforth: " + task["source"]
    return text + "\n" + protocol["instructions"][task["skill"]]


def feedback(vm, task, first):
    if task["skill"] not in CODE:
        raise InvalidRun("A prediction cannot receive the compiler's answer")
    try:
        result = check_definition(vm.session(), task, first)
    except Limit:
        return "No diagnostic available."
    if not result:
        return "Definition accepted by the checker."
    if not result["compiled"] and "diagnostic" in result:
        return result["diagnostic"]
    return "No diagnostic available."


def arms(task):
    if task["skill"] in CODE:
        return ("first", "review", "feedback")
    return ("first", "review")


def request(vm, task, protocol, arm, first=""):
    text = question(task, protocol)
    if arm != "first":
        text += "\nPrevious answer:\n" + first
        if arm == "feedback":
            text += "\nChecker: " + feedback(vm, task, first)
        text += "\n" + protocol["review"]
    return text


def collect(vm, records, protocol, complete, file):
    # Write once, with no resampling. A broken model invocation invalidates the run.
    with file.open("x", encoding="utf-8") as log:
        for row in records:
            task = row["task"]
            first = ""
            for arm in arms(task):
                prompt = request(vm, task, protocol, arm, first)
                response, finish = complete(prompt)
                if arm == "first":
                    first = response
                item = dict(id=task["id"], arm=arm, prompt=prompt, response=response, finish=finish)
                print(json.dumps(item, ensure_ascii=False), file=log, flush=True)


def replay(vm, records, protocol, file):
    lines = iter(file.read_text().splitlines())
    results = []
    for row in records:
        task = row["task"]
        first = ""
        for arm in arms(task):
            raw = next(lines, None)
            if raw is None:
                raise InvalidRun("Incomplete trial")
            record = json.loads(raw)
            if (record["id"] != task["id"] or record["arm"] != arm
                    or record["prompt"] != request(vm, task, protocol, arm, first)):
                raise InvalidRun("Prompt or order mismatch")
            if arm == "first":
                first = record["response"]
            result = score(vm, task, row["key"], record["response"])
            results.append(dict(id=task["id"], skill=task["skill"], arm=arm,
                                finish=record["finish"], **result))
    if next(lines, None) is not None:
        raise InvalidRun("Unexpected extra responses")
    return results


def totals(results):
    counts = {}
    for skill in SKILLS:
        rows = [r for r in results if r["skill"] == skill]
        initial = {r["id"]: r for r in rows if r["arm"] == "first"}
        if not initial:
            continue
        counts[skill] = {}
        for arm in arms({"skill": skill}):
            group = [r for r in rows if r["arm"] == arm]
            wins = sum(r["passed"] and not initial[r["id"]]["passed"] for r in group)
            losses = sum(not r["passed"] and initial[r["id"]]["passed"] for r in group)
            counts[skill][arm] = dict(
                total=len(group), correct=sum(r["passed"] for r in group),
                compiled=sum(r["compiled"] for r in group) if skill in CODE else None,
                gains=wins, losses=losses, truncated=sum(r["finish"] == "length" for r in group),
                failures=dict(Counter(r["reason"] for r in group if not r["passed"])),
            )
    return counts


def save_or_compare(path, data, save):
    if save:
        with path.open("xb") as out:
            out.write(encode(data))
    elif path.read_bytes() != encode(data):
        raise InvalidRun("Evidence changed: " + path.name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("freeze", "run", "replay"))
    parser.add_argument("directory", type=Path)
    parser.add_argument("--model", type=Path)
    args = parser.parse_args()
    directory = args.directory.resolve()
    if directory.is_relative_to(HERE.parents[1]):
        raise InvalidRun("Keep private trials outside the checkout")
    binary = directory / "kforth.wasm"
    vm = Sandbox(MODULE if args.mode == "freeze" else binary)
    controls(vm)
    if args.mode == "freeze":
        with binary.open("xb") as out:
            out.write(MODULE.read_bytes())
    manifest = hashes(directory)
    protocol = json.loads((HERE / "protocol.json").read_text())
    records = json.loads((directory / "tasks.json").read_text())
    validate(vm, records)
    if Counter(r["task"]["skill"] for r in records) != {k: protocol["per_skill"] for k in SKILLS}:
        raise InvalidRun("Unexpected denominators")
    save_or_compare(directory / "freeze.json", manifest, args.mode == "freeze")
    if args.mode == "freeze":
        print("Controls and all references passed. Frozen", digest(encode(manifest)))
        return
    log = directory / "responses.jsonl"
    if args.mode == "run":
        from model import local
        collect(vm, records, protocol, local(args.model, protocol), log)
    results = replay(vm, records, protocol, log)
    summary = dict(freeze=digest(encode(manifest)), responses=digest(log.read_bytes()),
                   scores=digest(encode(results)), skills=totals(results))
    save_or_compare(directory / "scores.json", results, args.mode == "run")
    save_or_compare(directory / "summary.json", summary, args.mode == "run")
    print(encode(summary).decode())


if __name__ == "__main__":
    main()
