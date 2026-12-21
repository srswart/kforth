"""Explicitly registered research requests only. Never route through checkout configuration."""
import http.client
import json
import time

from trial import digest, require

MODEL = 'gpt-4.1-2025-04-14'
ENDPOINT = 'https://api.openai.com/v1/chat/completions'


def registration(base, policy, tasks):
    for field in ('human_oracles', 'independent_review', 'data_terms_approved'):
        require(policy.get(field) is True, 'human review and data approval required')
    require(policy.get('reviewed') == [digest(t) for t in tasks], 'reviewed task set differs')
    for key in ('max_usd', 'input_nusd', 'output_nusd'):
        require(type(policy.get(key)) is int and policy[key] > 0, 'positive price and limit required')
    require(policy.get('primary') == base['primary'] == MODEL
            and base['hosted']['endpoint'] == ENDPOINT, 'unregistered destination')
    # Never copy free-form private review material into the report.
    return dict(base, scope='formal', authors='human oracles with independent review attested',
                hosted=dict(enabled=True, endpoint=ENDPOINT, timeout_seconds=12,
                            **{k:policy[k] for k in ('max_usd','input_nusd','output_nusd')}),
                privacy='Approved public prompts only. Retain private evidence through review. Exclude from training.')


def cost(policy, prompt, completion):
    return prompt*policy['input_nusd'] + completion*policy['output_nusd']


class OpenAI:
    """One shared ledger for B, C and D. Stop the trial on any transport error."""
    def __init__(self, policy, key):
        require(key and key.isascii() and key.isprintable() and ' ' not in key
                and 8 <= len(key) <= 1024, 'invalid OPENAI_API_KEY')
        self.key = key
        self.policy = policy
        self.remaining = policy['max_usd'] * 10**9

    def __call__(self, req):
        require(req.get('model') == MODEL and req.get('temperature') == 0
                and req.get('max_completion_tokens') == 48
                and set(req) == {'model','temperature','max_completion_tokens','messages'}
                and [m['role'] for m in req['messages']] == ['system','user'], 'unexpected request')
        data = json.dumps(req,ensure_ascii=False).encode()
        require(len(data) <= 16384 and self.key.encode() not in data, 'unsafe request')
        # Conservative byte upper bound plus framing. Abort if provider accounting differs.
        reserve = cost(self.policy, 17000, 48)
        require(self.remaining >= reserve, 'hosted budget exhausted')
        self.remaining -= reserve
        conn = http.client.HTTPSConnection('api.openai.com',timeout=12)
        start = time.monotonic()
        try:
            conn.request('POST','/v1/chat/completions',data,
                         {'Content-Type':'application/json','Authorization':'Bearer '+self.key})
            response = conn.getresponse()
            require(response.status == 200, 'hosted request rejected')
            raw = response.read(65537)
            require(len(raw) <= 65536 and time.monotonic()-start <= 12, 'late or oversized response')
            result = json.loads(raw)
        except (OSError,http.client.HTTPException,UnicodeError,json.JSONDecodeError):
            raise ValueError('hosted transport failed') from None
        finally:
            conn.close()
        require(result.get('model') == MODEL and self.key not in json.dumps(result),
                'unexpected model or credential echo')
        usage = result.get('usage',{})
        p,c = usage.get('prompt_tokens'),usage.get('completion_tokens')
        require(type(p) is int and type(c) is int and 0 < p <= 17000 and 0 <= c <= 48,
                'unexpected token accounting')
        self.remaining += reserve - cost(self.policy,p,c)
        return result
