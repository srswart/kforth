"""Publish only measured counts and durations after offline replay."""
from collections import Counter, defaultdict
import argparse
import json
from math import ceil
from pathlib import Path
import statistics

from experiment import plan, review, warm, settings, load
from hosted import cost
from trial import GROUPS, Runner, decide, digest, require


def timing(ns):
    if not ns:
        return None
    samples = sorted(ns)
    return dict(n=len(ns), median=statistics.median(samples)/1e6,
                p95=samples[ceil(.95*len(ns))-1]/1e6, total=sum(ns)/1e6)


def usage(call):
    counts = (call['response'] or {}).get('usage', {})
    for key in ('prompt_tokens','completion_tokens'):
        require(type(counts.get(key)) is int and counts[key] >= 0, 'token evidence missing')
    return counts


def aggregate(rows):
    n = len(rows)
    require(n > 0, 'empty stratum')
    accepted = sum(r['status'] == 'accepted' for r in rows)
    outcomes = Counter(r['score'] for r in rows)
    correct, wrong = outcomes['solved'], outcomes['false_accept']
    require(correct+wrong+outcomes['unscorable'] == accepted, 'missing judgment')
    calls = [c for r in rows for c in r['calls']]
    attempts = [a for r in rows for a in r['attempts']]
    stages = defaultdict(list)
    for a in attempts:
        stage = a['outcome'].split(' · ')[0]
        require(stage in ('accepted','Shape','Check','Examples','Contracts',
                          'Laws','Withheld','Agreement'), 'unknown phase')
        stages[stage].append(a['gate_ns'])
    require(len(stages['accepted']) == accepted, 'unexpected selection count')
    return dict(n=n, solved=correct, accepted=accepted, false_accepts=wrong, outcomes=dict(outcomes),
                solve_rate=correct/n, false_accept_risk=wrong/accepted if accepted and not outcomes['unscorable'] else None,
                candidates=len(attempts), enumeration=sum(r['enumerated'] for r in rows),
                proposals=len(calls), prompt_tokens=sum(usage(c)['prompt_tokens'] for c in calls),
                completion_tokens=sum(usage(c)['completion_tokens'] for c in calls),
                provider_calls_truncated=sum((c['response'] or {}).get('choices',[{}])[0].get('finish_reason')=='length' for c in calls),
                provider_fee_usd=0, search_ms=timing([r['elapsed_ns'] for r in rows]),
                gate_ms=timing([a['gate_ns'] for a in attempts]),
                proposer_ms=timing([c['elapsed_ns'] for c in calls]),
                full_ms=timing(stages['accepted']),
                failed_ms=timing([a['gate_ns'] for a in attempts if a['outcome'] != 'accepted']),
                stage_ms={stage: timing(xs) for stage,xs in sorted(stages.items())})


def disposition(stats, complete):
    counts = stats['outcomes']
    missing = any(counts.get(k,0) for k in ('infrastructure','unsupported','unscorable'))
    return decide(stats['solved'],stats['accepted'],complete and stats['n']==48 and not missing)


def by_goal(row, index):
    calls, attempts = row['calls'], row['attempts']
    return dict(index=index, group=row['group'], score=row['score'], attempts=len(attempts),
                attempts_to_acceptance=len(attempts) if row['status']=='accepted' else None,
                model_calls=len(calls), prompt_tokens=sum(usage(c)['prompt_tokens'] for c in calls),
                completion_tokens=sum(usage(c)['completion_tokens'] for c in calls),
                gate_ns=sum(a['gate_ns'] for a in attempts),
                model_ns=sum(c['elapsed_ns'] for c in calls), search_ns=row['elapsed_ns'])


def summarize(rows):
    require(Counter(r['group'] for r in rows)=={g:16 for g in GROUPS}, 'missing stratum')
    return dict(all=aggregate(rows), groups={g:aggregate([r for r in rows if r['group']==g])
                for g in GROUPS}, goals=[by_goal(row, i+1) for i,row in enumerate(rows)])


def publish(folder, expected, engine):
    seal=json.loads((folder/'freeze.json').read_text())
    require(digest(seal) == expected, 'unrecognized preregistration')
    warm(engine)
    review(folder, engine)
    conditions = {}
    cfg = settings(folder,seal,load(folder)[0])
    formal = cfg['scope']=='formal'
    complete = formal
    for condition,name in plan(formal):
        path=folder/f'{name}-{condition}.jsonl'
        rows = [json.loads(x) for x in path.read_text().splitlines()]
        summary = summarize(rows)
        conditions[f'{name}-{condition}'] = summary
        if name == cfg['primary']:
            for call in (c for r in rows for c in r['calls']):
                require(call['response'].get('model')==name,'model version changed')
            for stats in [summary['all'],*summary['groups'].values(),*summary['goals']]:
                stats['provider_fee_usd']=cost(cfg['hosted'],stats['prompt_tokens'],stats['completion_tokens'])/1e9
        complete &= all(row['score'] not in ('unsupported','infrastructure','unscorable') for row in rows)
    # Never substitute the best observed local score for the primary condition.
    decision='indeterminate'
    if formal:
        primary=conditions[cfg['primary']+'-D']['all']
        spend=sum(cost(cfg['hosted'],v['all']['prompt_tokens'],v['all']['completion_tokens'])
                  for k,v in conditions.items() if k.startswith(cfg['primary']+'-'))
        require(spend<=cfg['hosted']['max_usd']*10**9,'hosted cost exceeded')
        decision=disposition(primary,complete)
    return dict(protocol=cfg, freeze=seal, seal=expected,
                replay='exact for all cells' if formal else 'exact for all local cells',
                evidence_digest=digest((folder/'evidence.json').read_bytes()),
                conditions=conditions, hosted={k:{'planned':48,'observed':48 if formal else 0} for k in 'BCD'},
                planned=480, observed=sum(x['all']['n'] for x in conditions.values()),
                decision=decision, disposition='go' if decision=='go' else 'hold', human_reviewed=formal)


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('root',type=Path)
    parser.add_argument('seal')
    parser.add_argument('output',type=Path)
    args=parser.parse_args()
    runner=Runner()
    try:
        result=publish(args.root,args.seal,runner)
        args.output.write_text(json.dumps(result,indent=2)+'\n')
    finally:
        runner.close()
