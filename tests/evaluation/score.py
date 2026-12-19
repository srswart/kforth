"""Score kforth in a fresh, import-free Wasm instance. No generated host code."""
import json
import re
import threading
from pathlib import Path

import wasmtime as wasm

HERE = Path(__file__).resolve().parent
MODULE = HERE.parents[1] / "target/playground/kforth.wasm"
FUEL = 12_000_000
MEMORY = 32 << 20
TIME = 2
REPLY = 256 << 10
SOURCE = 4096
CODE = {"repair", "write"}


class InvalidRun(Exception):
    """Infrastructure, incompatible engine, invalid key or failed control."""


class Limit(Exception):
    """The candidate reached a declared resource limit."""


def category(reply):
    if not reply["error"]:
        return "ok"
    msg = reply["text"]
    if ": error at " not in msg:
        return "timeout" if "instruction budget" in msg else "runtime"
    reason = msg.split(": error at ", 1)[1].split(": ", 1)[-1]
    if "borrow" in reason or "loan" in reason:
        return "loan"
    if "owned" in reason or "independent copy" in reason:
        return "copy"
    if any(s in reason for s in ("expected `", "unterminated", "unclosed", "to end definition",
                                 "unexpected `", "expected a word name", "expected signature")):
        return "syntax"
    return "type"


class Sandbox:
    def __init__(self, path=MODULE):
        config = wasm.Config()
        config.consume_fuel = True
        config.epoch_interruption = True
        self.engine = wasm.Engine(config)
        self.module = wasm.Module.from_file(self.engine, str(path))
        if self.module.imports:
            raise InvalidRun("The scoring module must have zero imports")

    def session(self):
        store = wasm.Store(self.engine)
        store.set_limits(memory_size=MEMORY)
        store.set_epoch_deadline(1)
        store.set_fuel(FUEL)
        exports = wasm.Instance(store, self.module, []).exports(store)
        return Session(self.engine, store, exports)


class Session:
    def __init__(self, engine, store, exports):
        self.engine, self.store, self.exports = engine, store, exports

    def submit(self, source, *, fresh=False):
        raw = source.encode()
        if len(raw) > SOURCE:
            raise Limit("source-limit")
        f, store = self.exports, self.store
        memory = f["memory"]
        store.set_fuel(FUEL)
        store.set_epoch_deadline(1)
        timer = threading.Timer(TIME, self.engine.increment_epoch)
        timer.start()
        try:
            memory.write(store, raw, f["prepare"](store, len(raw)))
            address = f["evaluate"](store, int(fresh), len(raw))
            size = f["reply_size"](store)
            if size > REPLY:
                raise Limit("reply-limit")
            data = memory.read(store, address, address + size)
        except wasm.Trap as error:
            if "all fuel consumed" in str(error) or "epoch deadline" in str(error) or "interrupt" in str(error):
                raise Limit("timeout") from error
            raise InvalidRun("Unexpected Wasm trap") from error
        finally:
            timer.cancel()
            timer.join()
        result = json.loads(data)
        if result["version"] != "0.12.0" or result["continuing"]:
            raise InvalidRun("Incompatible engine or incomplete probe")
        return result


def observe(reply):
    return {
        "stack": [int(cell["value"]) if cell["type"] == "i32" else cell
                  for cell in reply["stack"]],
        "output": reply["output"],
        "error": category(reply),
    }


def clean(response):
    """Allow a single Markdown fence, never extract a substring from prose."""
    match = re.fullmatch(r"```[\w+-]*\n(.*?)\n```", response.strip(), re.S)
    return (match[1] if match else response).strip()


def failure(reason, compiled=None, **detail):
    return dict(passed=False, reason=reason, compiled=compiled, **detail)


def check_definition(session, task, response):
    """This phase has no probe or key, so its diagnostics can be shown to a model."""
    source = clean(response)
    if not source.startswith(":"):
        return failure("format", False)
    reply = session.submit(source, fresh=True)
    if reply["error"]:
        kind = category(reply)
        return failure(kind, kind == "runtime", diagnostic=reply["text"][:512])
    signature = (task["word"].lower(), task["effect"])
    words = [(w["name"].lower(), w["effect"]) for w in reply["words"] if w["user"]]
    if signature not in words or reply["output"] or reply["stack"]:
        return failure("contract", True)
    return None


def prediction(task, key, response):
    answer = clean(response)
    if task["skill"] == "trace":
        try:
            answer = json.loads(answer)
        except (ValueError, RecursionError):
            return failure("format")
        if not isinstance(answer, list) or any(type(x) is not int for x in answer):
            return failure("format")
        reason = "stack"
    else:
        answer = answer.lower()
        if answer not in ("ok", "syntax", "loan", "copy", "type", "runtime"):
            return failure("format")
        reason = "diagnosis"
    if answer != key["answer"]:
        return failure(reason, expected=key["answer"], observed=answer)
    return dict(passed=True, compiled=None)


def score(vm, task, key, response):
    if not response.strip():
        return failure("missing", False if task["skill"] in CODE else None)
    if task["skill"] not in CODE:
        return prediction(task, key, response)
    compiled = False
    for number, probe in enumerate(key["probes"], 1):
        # Recreate the submitted definition and all mutable state for every probe.
        session = vm.session()
        try:
            rejected = check_definition(session, task, response)
            if rejected:
                return rejected
            compiled = True
            reply = session.submit(probe["input"])
        except Limit as error:
            return failure(str(error), compiled, probe=number)
        expected = dict(stack=probe["stack"], output=probe.get("output", ""), error=probe.get("error", "ok"))
        actual = observe(reply)
        different = [k for k in ("error", "stack", "output") if actual[k] != expected[k]]
        if different:
            reason = actual["error"] if "error" in different and actual["error"] != "ok" else different[0]
            return failure(reason, True, probe=number, input=probe["input"], differences=different,
                           expected=expected, observed=actual, diagnostic=reply["text"] if reply["error"] else "")
    return dict(passed=True, compiled=compiled)


def validate(vm, records):
    """Audit every private reference before generation and again before replay."""
    seen = set()
    for record in records:
        task, key = record["task"], record["key"]
        name, skill = task["id"], task["skill"]
        if name in seen or skill not in CODE | {"trace", "diagnose"} or not task["prompt"].strip():
            raise InvalidRun("Invalid or duplicate task")
        seen.add(name)
        if skill in CODE:
            if len(key["probes"]) < 2 or not score(vm, task, key, key["reference"])["passed"]:
                raise InvalidRun("Bad reference or probes for " + name)
        else:
            observed = observe(vm.session().submit(task["source"], fresh=True))
            if skill == "trace":
                if observed != dict(stack=key["answer"], error="ok", output=""):
                    raise InvalidRun("Wrong trace key for " + name)
            elif observed["error"] != key["answer"]:
                raise InvalidRun("Wrong diagnostic for " + name)
    if not seen:
        raise InvalidRun("Empty evaluation set")


def controls(vm):
    records = json.loads((HERE / "controls.json").read_text())
    validate(vm, records)
    cases = [(r, c) for r in records for c in r["controls"]]

    def run(order):
        scores = {}
        for data, sample in order:
            result = score(vm, data["task"], data["key"], sample["response"])
            actual = result.get("reason", "pass")
            if (actual != sample["expect"] or result["compiled"] != sample["compiled"]
                    or result.get("probe") != sample.get("probe")):
                raise InvalidRun(f"Failed control {sample['name']}: {result}")
            scores[sample["name"]] = result
        return scores

    baseline = run(cases)
    if len(baseline) != len(cases) or baseline != run(reversed(cases)):
        raise InvalidRun("Duplicate control or order dependence")
    session = vm.session()
    session.submit('4 variable n 77', fresh=True)
    bad = observe(session.submit('99 n ! 65 emit 1 0 /'))
    after = observe(session.submit('n @'))
    if (bad != dict(stack=[77], output="", error="runtime")
            or after != dict(stack=[77, 4], output="", error="ok")):
        raise InvalidRun("Rejected submission leaked state")
    return baseline


if __name__ == "__main__":
    print(json.dumps(controls(Sandbox()), indent=2, ensure_ascii=False))
