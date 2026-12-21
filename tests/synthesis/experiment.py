"""Offline pilot. Run from the checkout. Never print private programs or completions."""
import argparse
import datetime
import importlib.metadata
import json
import os
import platform
import subprocess
from pathlib import Path

from trial import ROOT, DRIVER, Runner, digest, run, replay, validate, require

HERE = Path(__file__).resolve().parent
PROTOCOL = json.loads((HERE/'protocol.json').read_text())
MODELS = PROTOCOL['models']


def save(path, value):
    with path.open('x') as out:
        print(json.dumps(value, indent=2), file=out)


def warm(engine):
    src = 'goal: warm ( i32 -- i32 ) using: 1+ T{ 17 warm -> 18 }T ;'
    require(engine.query('verify', src, body='1+'), 'bad warmup')


def plan():
    yield 'A', 'shared'
    for name in MODELS:
        for condition in 'BCD':
            yield condition, name


def load(root):
    raw = (root/'tasks.json').read_bytes()
    return json.loads(raw), digest(raw)


def freeze(root, engine, previous):
    tasks, corpus = load(root)
    refs = [ROOT/'docs/learning/practice.jsonl', ROOT/'tests/evaluation/primer.json',
            HERE/'test_trial.py', *previous]
    require(len(previous) >= 2, 'include both earlier trials in the overlap check')
    validate(engine, tasks, [p.read_text() for p in refs])
    record = dict(protocol=digest(PROTOCOL), corpus=corpus, driver=digest(DRIVER.read_bytes()),
                  sources={p.name:digest(p.read_bytes()) for p in
                           [HERE/'trial.py', HERE/'driver.rs', HERE/'experiment.py', ROOT/'Cargo.lock']},
                  exclusions=[digest(p.read_bytes()) for p in refs],
                  date=datetime.datetime.now(datetime.UTC).isoformat(),
                  head=subprocess.check_output(['git','rev-parse','HEAD'], text=True).strip(),
                  cpu=next((x.split(':')[-1].strip() for x in Path('/proc/cpuinfo').read_text().splitlines()
                            if 'model name' in x), 'unknown') if Path('/proc/cpuinfo').exists() else platform.processor(),
                  os=platform.platform(), rust=subprocess.check_output(['rustc','-V'],text=True).strip())
    save(root/'freeze.json', record)
    print('Frozen pilot',digest(record),'48 positives, 48 mutants')


def provider(name, path):
    from llama_cpp import Llama
    cfg = PROTOCOL['generation']
    require(digest(path.read_bytes()) == MODELS[name], 'incorrect weights')
    ver = importlib.metadata.version('llama-cpp-python')
    require(f'llama-cpp-python {ver}' == PROTOCOL['engine'], 'wrong inference engine')
    model = Llama(model_path=str(path), n_ctx=cfg['context'], n_threads=cfg['threads'],
                  n_threads_batch=cfg['threads'], seed=cfg['seed'], verbose=False)
    def answer(req):
        require(req['model'] == name and req['max_completion_tokens'] == cfg['max_tokens'], 'request drift')
        prompt = ''.join('<|im_start|>'+m['role']+'\n'+m['content']+'<|im_end|>\n' for m in req['messages'])
        prompt += '<|im_start|>assistant\n<think>\n\n</think>\n\n'
        require(len(model.tokenize(prompt.encode(), special=True))+cfg['max_tokens'] <= cfg['context'],
                'would truncate')
        result = model(prompt, temperature=cfg['temperature'], repeat_penalty=cfg['repeat_penalty'],
                       stop=cfg['stop'], max_tokens=cfg['max_tokens'])
        choice = result['choices'][0]
        return dict(choices=[dict(message=dict(content=choice['text']),finish_reason=choice['finish_reason'])],
                    usage=result['usage'])
    return answer


def collect(root, engine, weights):
    tasks, corpus = load(root)
    seal = json.loads((root/'freeze.json').read_text())
    require(corpus == seal['corpus'] and digest(PROTOCOL) == seal['protocol']
            and digest(DRIVER.read_bytes()) == seal['driver'], 'freeze mismatch')
    for p in [HERE/'trial.py', HERE/'driver.rs', HERE/'experiment.py', ROOT/'Cargo.lock']:
        require(seal['sources'][p.name] == digest(p.read_bytes()), 'source changed')
    require(len(weights)==len(MODELS), 'supply both weights in protocol order')
    for (name, sha),path in zip(MODELS.items(), weights):
        require(digest(path.read_bytes()) == sha, 'wrong weights for '+name)
    positions = dict(zip(MODELS,weights))
    for condition, name in plan():
        file = root/f'{name}-{condition}.jsonl'
        ask = provider(name,positions[name]) if condition!='A' else None
        with file.open('x') as stream:
            for i, task in enumerate(tasks):
                row = run(engine, task, condition, name, ask)
                print(json.dumps(row,ensure_ascii=False), file=stream, flush=True)
                if (i+1)%8==0:
                    print(datetime.datetime.now(datetime.UTC).isoformat(),name,condition,i+1,flush=True)
        del ask
    save(root/'evidence.json', inventory(root))


def inventory(root):
    return {p.name:digest(p.read_bytes()) for p in [root/'freeze.json', root/'tasks.json',
            *[root/f'{m}-{c}.jsonl' for c,m in plan()]]}


def review(root, engine):
    tasks, corpus = load(root)
    seal = json.loads((root/'freeze.json').read_text())
    require(corpus==seal['corpus'] and digest(PROTOCOL)==seal['protocol'], 'corpus or protocol drift')
    require(inventory(root)==json.loads((root/'evidence.json').read_text()),'modified evidence')
    for c,m in plan():
        path=root/f'{m}-{c}.jsonl'
        rows=[json.loads(x) for x in path.read_text().splitlines()]
        require(len(tasks)==len(rows)==48, 'incomplete matrix')
        for task,row in zip(tasks, rows):
            require((row['condition'],row['model'])==(c,m),'wrong condition')
            replay(engine,task,row)
        print('Exact replay',m,c,len(rows))


if __name__=='__main__':
    os.umask(0o077)
    parser=argparse.ArgumentParser()
    parser.add_argument('mode',choices=['freeze','collect','review'])
    parser.add_argument('root',type=Path)
    parser.add_argument('inputs',nargs='*',type=Path)
    args=parser.parse_args()
    folder=args.root.resolve()
    require(not folder.is_relative_to(ROOT) and folder.stat().st_mode & 0o077 == 0,'need a private external directory')
    runner=Runner()
    try:
        warm(runner)
        if args.mode=='review':
            review(folder,runner)
        elif args.mode=='freeze':
            freeze(folder,runner,args.inputs)
        else:
            collect(folder,runner,args.inputs)
    finally:
        runner.close()
