"""Publish only measured counts and durations after offline replay."""
from collections import Counter, defaultdict
import argparse
import json
from math import ceil
from pathlib import Path
import statistics

from experiment import PROTOCOL, plan, review, warm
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
    for condition,name in plan():
        path=folder/f'{name}-{condition}.jsonl'
        conditions[f'{name}-{condition}'] = summarize([json.loads(x) for x in path.read_text().splitlines()])
    # Never substitute the best observed local score for the primary condition.
    return dict(protocol=PROTOCOL, freeze=seal, seal=expected, replay='exact for all local cells',
                evidence_digest=digest((folder/'evidence.json').read_bytes()),
                conditions=conditions, hosted={k:{'planned':48,'observed':0} for k in 'BCD'},
                planned=480, observed=sum(x['all']['n'] for x in conditions.values()),
                decision='indeterminate', disposition='hold', human_reviewed=False)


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
