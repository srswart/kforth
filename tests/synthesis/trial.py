"""Separate the prompt, the seven checks and the post-selection scorer."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import os
import copy
import json
import re
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
DRIVER = ROOT / 'target/release/examples/synthesis_trial'
GROUPS = ('arithmetic', 'ownership', 'structure')


def digest(data):
    if isinstance(data, str):
        data = data.encode()
    if not isinstance(data, bytes):
        data = json.dumps(data, sort_keys=True, ensure_ascii=False, separators=(',', ':')).encode()
    return sha256(data).hexdigest()


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


class Runner:
    def __init__(self, driver=DRIVER):
        self.proc = subprocess.Popen([driver], text=True, stdin=subprocess.PIPE,
                                     stdout=subprocess.PIPE, encoding='utf-8',
                                     env={k:v for k,v in os.environ.items() if not k.endswith('_KEY')})

    def close(self):
        self.proc.stdin.close()
        self.proc.stdout.close()
        self.proc.wait(timeout=10)

    def query(self, action, source, ask=None, **args):
        value = dict(action=action, source=source, **args)
        while True:
            print(json.dumps(value), file=self.proc.stdin, flush=True)
            packet = json.loads(self.proc.stdout.readline())
            if 'request' in packet:
                require(ask is not None, 'unexpected model request')
                try:
                    value = ask(packet['request'])
                except Exception:
                    # Finish the outstanding turn before a subsequent control.
                    print('null', file=self.proc.stdin, flush=True)
                    self.proc.stdout.readline()
                    raise
                continue
            if 'error' in packet:
                raise ValueError(packet['error'])
            return packet['result']


def normalized(text):
    return ' '.join(text.casefold().split())


def reference_text(text):
    # A serialized newline or quote can conceal a source match in JSON or JSONL.
    yield normalized(text)
    try:
        records = [json.loads(text)]
    except json.JSONDecodeError:
        records = []
        for line in text.splitlines():
            try:
                records.append(json.loads(line))
            except json.JSONDecodeError:
                continue
    while records:
        value = records.pop()
        if isinstance(value, list):
            records.extend(value)
        elif isinstance(value, dict):
            records.extend(value.values())
        elif isinstance(value, str):
            yield normalized(value)


def validate(engine, tasks, exclusions, control=False):
    if not control:
        require(Counter(t['group'] for t in tasks) == {g: 16 for g in GROUPS}, 'bad strata')
    seen = set()
    corpus = [part for text in exclusions for part in reference_text(text)]
    for task in tasks:
        name, source, oracle = task['id'], task['source'], task['oracle']
        require(name not in seen and re.fullmatch('[a-z0-9-]+', name), 'bad task id')
        seen.add(name)
        for text in (source, oracle):
            key = normalized(text)
            require(key and not any(key in item for item in corpus), 'overlap')
            corpus.append(key)
        require('goal:' in source and 'test:' in oracle and 'T{' in oracle, 'missing oracle')
        require(engine.query('verify', source, body=task['known']), f'{name} known gate')
        for key in ['known', 'mutant']:
            passed = engine.query('score', source, body=task[key], oracle=oracle)
            require(passed == (key == 'known'), f'{name} {key} control')


def run(engine, task, condition, model, provider, profile=None):
    calls = []

    def ask(prompt):
        require(condition != 'A' and len(calls) < (1 if condition == 'B' else 8), 'call limit')
        require(task['oracle'] not in prompt and 'ORACLE_CANARY' not in prompt, 'oracle leak')
        request = json.loads(prompt)
        if profile is not None:
            require(request['model'] == model, 'driver model differs from profile')
            request = dict(model=model, messages=request['messages'], **profile)
            prompt = json.dumps(request, sort_keys=True, ensure_ascii=False, separators=(',', ':'))
        start = time.monotonic_ns()
        response = provider(request)
        calls.append(dict(prompt=prompt, sha256=digest(prompt), response=response,
                          elapsed_ns=time.monotonic_ns() - start))
        return response

    source = task['source']
    result = engine.query('search', source, ask=ask, condition=condition, model=model)
    status = result['status']
    if status == 'accepted':
        try:
            ok = engine.query('score', source, body=result['winner'], oracle=task['oracle'])
            status = 'solved' if ok else 'false_accept'
        except ValueError:
            status = 'unscorable'
    return dict(id=task['id'], group=task['group'], condition=condition, model=model,
                task_digest=digest(task), calls=calls, score=status, **result)


def semantics(row):
    item = copy.deepcopy(row)
    for obj, field in ([(item, 'elapsed_ns'), (item, 'enum_ns')]
                       + [(c, 'elapsed_ns') for c in item['calls']]
                       + [(a, 'gate_ns') for a in item['attempts']]):
        n = obj.pop(field, None)
        require(type(n) is int and n >= 0, 'missing timing provenance')
    return item


def replay(engine, task, stored, profile=None):
    calls = iter(stored['calls'])

    def recorded(prompt):
        call = next(calls, None)
        require(call is not None and prompt == json.loads(call['prompt']), 'prompt mismatch')
        return call['response']

    rebuilt = run(engine, task, stored['condition'], stored['model'], recorded, profile)
    require(semantics(stored) == semantics(rebuilt), 'inconsistent trial evidence')
    return rebuilt


def decide(correct, accepted, complete):
    require(0 <= correct <= accepted <= 48, 'invalid denominator')
    if not complete or accepted == 0:
        return 'indeterminate'
    return 'go' if correct >= 29 and 20 * (accepted - correct) <= accepted else 'hold'
