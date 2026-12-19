"""Phase 14A. Reuse the frozen first-answer scorer for a matched 2 × 2 trial."""
import argparse
from collections import Counter
import json
from pathlib import Path

from score import CODE, HERE, MODULE, InvalidRun, Sandbox, controls, observe, score, validate
from trial import SKILLS, digest, encode, hashes, question, save_or_compare

ARMS = ("small", "small_lesson", "large", "large_lesson")
PAIRS = {"lesson_small": (0, 1), "lesson_large": (2, 3),
         "size_reference": (0, 2), "size_lesson": (1, 3)}


def primer(vm, examples):
    lines = ["Worked kforth lesson. Study these examples. Give only the requested final answer."]
    for example in examples:
        session = vm.session()
        src = example["source"]
        actual = observe(session.submit(src, fresh=True))
        lines.extend([example["goal"], src])
        if "call" in example:
            if actual != dict(stack=[], output="", error="ok"):
                raise InvalidRun("Broken lesson definition")
            actual = observe(session.submit(example["call"]))
            lines.append(example["call"])
        if "error" in example:
            correct = actual["error"] == example["error"]
            lines.append("Diagnosis: " + example["error"])
        else:
            correct = actual == dict(stack=example["stack"], output=example.get("output", ""), error="ok")
            if "steps" in example:
                lines.append(example["steps"])
            if "output" in example:
                lines.append("Printed: " + example["output"])
            lines.append("Final stack: " + json.dumps(example["stack"]))
        if not correct:
            raise InvalidRun("Wrong worked example: " + src)
    return "\n".join(lines)


def condition(baseline, config, lesson, arm):
    model = dict(baseline["model"])
    if arm.startswith("large"):
        for field in ("name", "weights", "sha256"):
            model[field] = config["large"][field]
    suffix = "\n\n" + lesson if arm.endswith("_lesson") else ""
    return dict(baseline, system=baseline["system"] + suffix, model=model)


def prompts(records, baseline):
    # No keys, reference code, probe values or earlier completions go to generation.
    return {r["task"]["id"]: question(r["task"], baseline) for r in records}


def collect(questions, arm, complete, path):
    with path.open("x", encoding="utf-8") as out:
        for name, prompt in questions.items():
            answer, finish = complete(prompt)
            entry = dict(arm=arm, id=name, prompt=prompt, response=answer, finish=finish)
            print(json.dumps(entry, ensure_ascii=False), file=out, flush=True)


def replay(vm, records, baseline, directory):
    questions = prompts(records, baseline)
    rows = {key: {} for key in questions}
    for arm in ARMS:
        entries = (directory / (arm + ".jsonl")).read_text().splitlines()
        if len(entries) != len(records):
            raise InvalidRun("Wrong response count for " + arm)
        for data, line in zip(records, entries):
            item = json.loads(line)
            task = data["task"]
            name = task["id"]
            if (item["arm"] != arm or item["id"] != name or item["prompt"] != questions[name]
                    or item["finish"] not in ("stop", "length") or not isinstance(item["response"], str)):
                raise InvalidRun("Mismatched response for " + arm)
            result = score(vm, task, data["key"], item["response"])
            rows[name][arm] = dict(finish=item["finish"], **result)
    return rows


def summarize(records, rows):
    summary = {}
    groups = {r["task"]["id"]: r["task"]["skill"] for r in records}
    for skill in (*SKILLS, "overall"):
        subset = [rows[k] for k in groups if skill == "overall" or groups[k] == skill]
        counts = {}
        for arm in ARMS:
            results = [r[arm] for r in subset]
            counts[arm] = dict(
                correct=sum(r["passed"] for r in results),
                accepted=sum(r["compiled"] for r in results if r["compiled"] is not None),
                truncated=sum(r["finish"] == "length" for r in results),
                failures=dict(Counter(r["reason"] for r in results if not r["passed"])))
        pairs = {}
        for label, (i, j) in PAIRS.items():
            aligned = [(r[ARMS[i]]["passed"], r[ARMS[j]]["passed"]) for r in subset]
            pairs[label] = dict(gained=aligned.count((False, True)), lost=aligned.count((True, False)),
                                both=aligned.count((True, True)), neither=aligned.count((False, False)))
        summary[skill] = dict(total=len(subset), code=sum(groups[k] in CODE for k in groups
                             if skill == "overall" or groups[k] == skill), arms=counts, pairs=pairs)
    return summary


def verify_set(vm, records, n):
    validate(vm, records)
    if Counter(r["task"]["skill"] for r in records) != {skill: n for skill in SKILLS}:
        raise InvalidRun("Wrong sample size")
    for record in records:
        task, key = record["task"], record["key"]
        if task["skill"] == "repair" and score(vm, task, key, task["source"])["passed"]:
            raise InvalidRun("Repair already passes")
        if task["skill"] in CODE and len({p["input"] for p in key["probes"]}) < 2:
            raise InvalidRun("Need distinct probes")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["freeze", "run", "score", "replay"])
    parser.add_argument("directory", type=Path)
    parser.add_argument("--arm", choices=ARMS)
    parser.add_argument("--weights", type=Path)
    args = parser.parse_args()
    root = args.directory.resolve()
    if root.is_relative_to(HERE.parents[1]):
        raise InvalidRun("Use a private directory outside the checkout")
    config = json.loads((HERE / "comparison.json").read_text())
    baseline = json.loads((HERE / "protocol.json").read_text())
    records = json.loads((root / "tasks.json").read_text())
    freezing = args.mode == "freeze"
    binary = root / "kforth.wasm"
    if freezing:
        with binary.open("xb") as out:
            out.write(MODULE.read_bytes())
    manifest = hashes(root)
    for file in ("compare.py", "primer.json", "comparison.json"):
        manifest[file] = digest((HERE / file).read_bytes())
    if manifest["kforth.wasm"] != config["wasm"]:
        raise InvalidRun("Unexpected interpreter")
    vm = Sandbox(binary)
    controls(vm)
    lesson = primer(vm, json.loads((HERE / "primer.json").read_text()))
    verify_set(vm, records, config["per_skill"])
    questions = prompts(records, baseline)
    if len(set(questions.values())) != len(records):
        raise InvalidRun("Duplicate prompt")
    conditions = {a: condition(baseline, config, lesson, a) for a in ARMS}
    manifest["requests"] = digest(encode([conditions, questions]))
    save_or_compare(root / "freeze.json", manifest, freezing)
    if freezing:
        print("Frozen", digest(encode(manifest)))
    elif args.mode == "run":
        if not args.arm or not args.weights:
            parser.error("run needs --arm and --weights")
        from model import local
        complete = local(args.weights, conditions[args.arm])
        collect(questions, args.arm, complete, root / (args.arm + ".jsonl"))
    else:
        rows = replay(vm, records, baseline, root)
        summary = dict(freeze=digest(encode(manifest)), scores=digest(encode(rows)),
                       logs={a: digest((root / (a + ".jsonl")).read_bytes()) for a in ARMS},
                       results=summarize(records, rows))
        save_or_compare(root / "scores.json", rows, args.mode == "score")
        save_or_compare(root / "summary.json", summary, args.mode == "score")
        print(encode(summary["results"]["overall"]).decode())


if __name__ == "__main__":
    main()
