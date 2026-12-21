"""Run or replay the six public controls against a loaded loopback model."""
import argparse
import http.client
import json
from pathlib import Path

from trial import ROOT, Runner, digest, replay, require, run, validate

PLAN = ROOT / "docs/evaluations/phase-20d-harder-public-plan.json"
HOST = "127.0.0.1"
PORT = 1234
ROUTE = "/v1/chat/completions"
CAPS = (2048, 6144)


def write(path, data):
    with path.open("x", encoding="utf-8") as handle:
        json.dump(data, handle, indent=2, ensure_ascii=False)
        handle.write("\n")


def exchange(route, request=None):
    # Literal loopback only, no proxy, redirects, credentials or transport retries.
    conn = http.client.HTTPConnection(HOST, PORT, timeout=600)
    try:
        body = None if request is None else json.dumps(request, ensure_ascii=False,
                   sort_keys=True, separators=(",", ":")).encode()
        conn.request("GET" if body is None else "POST", route, body,
                     {"Content-Type": "application/json"})
        response = conn.getresponse()
        require(response.status == 200, f"HTTP {response.status}")
        data = response.read(262145)
        require(len(data) <= 262144, "oversize response")
        return json.loads(data)
    finally:
        conn.close()


def collect(engine, tasks, model, folder, cap):
    profile = {"max_tokens": cap, "temperature": 0}
    models = exchange("/api/v1/models")["models"]
    meta = next(m for m in models if any(i["id"] == model for i in m["loaded_instances"]))
    require(model in [m["id"] for m in exchange("/v1/models")["data"]], "model unavailable")
    reasoning = meta.get("capabilities", {}).get("reasoning")
    if reasoning is not None:
        require("low" in reasoning["allowed_options"], "low reasoning unavailable")
        profile["reasoning_effort"] = "low"
    instance = next(i for i in meta["loaded_instances"] if i["id"] == model)
    require(instance["config"]["context_length"] >= cap + 1024, "insufficient prompt headroom")
    validate(engine, tasks, [], control=True)
    initial = {}
    for task in tasks:
        for condition in ("B", "C"):
            # Exercise the actual request and replay path without sending a completion.
            row = run(engine, task, condition, model, lambda req: {"choices": [{
                "message": {"content": task["known"]}, "finish_reason": "stop"}]}, profile)
            require(row["score"] == "solved", "preflight")
            replay(engine, task, row, profile)
            first = row["calls"][0]["sha256"]
            require(initial.setdefault(task["id"], first) == first, "condition prompt drift")
    folder.mkdir(parents=True, exist_ok=False)
    write(folder / "freeze.json", dict(model=model, metadata=meta, fields=profile,
          endpoint=f"http://{HOST}:{PORT}{ROUTE}", plan_sha256=digest(PLAN.read_bytes()),
          first_request_sha256=initial, conditions={"B": 1, "C": 8},
          reasoning_setting=profile.get("reasoning_effort", "server default; effort options not advertised"),
          settings_limits="Other sampler settings use server defaults. Per-call effective settings are not exposed."))
    for task in tasks:
        for condition in ("B", "C"):
            name = f"{task['id']}-{condition}"
            dispatches = []

            def propose(req):
                require(req["model"] == model, "model mismatch")
                sha = digest(req)
                require(dispatches or sha == initial[task["id"]], "first request changed")
                dispatches.append(sha)
                write(folder / f"{name}-request-{len(dispatches)}.json", {"sha256": sha})
                try:
                    response = exchange(ROUTE, req)
                    require(response.get("model") == model, "unexpected returned model")
                    # Retain the checker input and usage. Omit private reasoning and unrelated fields.
                    return dict(model=model, usage=response.get("usage"), choices=[
                        dict(finish_reason=c.get("finish_reason"), message={
                            k: c["message"][k] for k in ("content", "refusal") if k in c["message"]})
                        for c in response["choices"]])
                except (OSError, ValueError, KeyError, http.client.HTTPException) as exc:
                    error = str(exc) if type(exc) is ValueError else type(exc).__name__
                    write(folder / f"{name}-error.json", {"transport": error})
                    return None

            row = run(engine, task, condition, model, propose, profile)
            write(folder / f"{name}.json", row)
            print(name, row["score"], len(dispatches), flush=True)


def review(engine, tasks, folder, completed_only=False):
    frozen = json.loads((folder / "freeze.json").read_text())
    require(frozen["plan_sha256"] == digest(PLAN.read_bytes()), "plan changed")
    for task in tasks:
        for condition in ("B", "C"):
            name = f"{task['id']}-{condition}"
            path = folder / f"{name}.json"
            if completed_only and not path.exists():
                print(name, "no completed observation")
                continue
            row = json.loads(path.read_text())
            require(row["model"] == frozen["model"] and row["condition"] == condition, "cell mismatch")
            for i, call in enumerate(row["calls"], 1):
                before = json.loads((folder / f"{name}-request-{i}.json").read_text())
                require(call["sha256"] == before["sha256"], "dispatch mismatch")
            require(row["calls"][0]["sha256"] == frozen["first_request_sha256"][task["id"]], "freeze mismatch")
            replay(engine, task, row, frozen["fields"])
            print(name, "exact")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("collect", "replay"))
    parser.add_argument("folder", type=Path)
    parser.add_argument("--completed-only", action="store_true", help="replay completed cells of an interrupted run")
    parser.add_argument("--model")
    parser.add_argument("--cap", type=int, choices=CAPS, default=2048)
    args = parser.parse_args()
    tasks = json.loads(PLAN.read_text())["tasks"]
    engine = Runner()
    try:
        if args.mode == "collect":
            require(args.model, "supply an exact loaded --model ID")
            collect(engine, tasks, args.model, args.folder, args.cap)
        else:
            review(engine, tasks, args.folder, args.completed_only)
    finally:
        engine.close()
