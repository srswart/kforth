"""Explicitly registered research requests only. Never route through checkout configuration."""
import http.client
import json
import re
import time
import urllib.error
import urllib.request

from trial import digest, require

ENDPOINT = 'https://api.openai.com/v1/chat/completions'


def validate_profiles(profiles, base):
    require(isinstance(profiles, dict) and set(profiles) == {'purpose', 'primary', 'models'}
            and profiles['purpose'] in ('formal', 'exploratory'),
            'expected purpose, primary and models in profile file')
    primary = profiles['primary']
    require(isinstance(primary, str) and len(primary) <= 128
            and re.fullmatch(r'[a-z][a-z0-9.-]*-\d{4}-\d{2}-\d{2}', primary, re.ASCII),
            'primary must be a dated OpenAI model ID')
    models = profiles['models']
    require(isinstance(models, dict) and set(models) == {*base['models'], primary},
            'expected both pinned local models and one hosted primary')
    for name, fields in models.items():
        require(isinstance(fields, dict), 'expected model generation settings')
        limit = fields.get('max_completion_tokens')
        require(type(limit) is int and 1 <= limit <= base['generation']['max_tokens'], 'invalid completion limit')
        if name == primary:
            require(set(fields) <= {'max_completion_tokens', 'temperature', 'reasoning_effort'},
                    'unknown hosted setting')
            if 'reasoning_effort' in fields:
                require(fields['reasoning_effort'] in ('none', 'minimal', 'low', 'medium', 'high', 'xhigh'),
                        'invalid reasoning effort')
        else:
            require(set(fields) == {'max_completion_tokens', 'temperature'}
                    and limit < base['generation']['context'], 'invalid local settings')
        if 'temperature' in fields:
            require(type(fields['temperature']) in (int, float) and fields['temperature'] == 0,
                    'only greedy or omitted temperature is supported')
    return profiles


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def check_key(key):
    require(isinstance(key, str) and key.isascii() and key.isprintable() and ' ' not in key
            and 8 <= len(key) <= 1024, 'invalid OPENAI_API_KEY')


def exchange(url, key, data=None):
    """Use the environment's proxy and CA store. Never emit request or response bodies."""
    check_key(key)
    req = urllib.request.Request(url, data=data,
                                 headers={'Content-Type': 'application/json',
                                          'Authorization': 'Bearer ' + key})
    start = time.monotonic()
    try:
        with urllib.request.build_opener(NoRedirect()).open(req, timeout=12) as response:
            require(response.status == 200, 'unexpected hosted status')
            raw = response.read(65537)
            require(len(raw) <= 65536 and time.monotonic() - start <= 12, 'late or oversized response')
            result = json.loads(raw)
    except urllib.error.HTTPError as err:
        err.close()
        raise ValueError(f'hosted HTTP {err.code}') from None
    except (OSError, http.client.HTTPException, UnicodeError, json.JSONDecodeError):
        raise ValueError('hosted transport failed') from None
    require(isinstance(result, dict) and key not in json.dumps(result), 'invalid or unsafe response')
    return result


def registration(base, policy, tasks, profiles=None):
    for field in ('human_oracles', 'independent_review', 'data_terms_approved'):
        require(policy.get(field) is True, 'human review and data approval required')
    require(policy.get('reviewed') == [digest(t) for t in tasks], 'reviewed task set differs')
    for key in ('max_usd', 'input_nusd', 'output_nusd'):
        require(type(policy.get(key)) is int and policy[key] > 0, 'positive price and limit required')
    if profiles is not None:
        validate_profiles(profiles, base)
        require(profiles['purpose'] == 'formal', 'exploratory profiles cannot register a formal comparison')
        base = dict(base, primary=profiles['primary'], model_profiles=profiles['models'])
    require(policy.get('primary') == base['primary']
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
    def __init__(self, policy, key, model, fields):
        check_key(key)
        self.model = model
        self.fields = fields
        self.key = key
        self.policy = policy
        self.remaining = policy['max_usd'] * 10**9

    def __call__(self, req):
        require({k: v for k, v in req.items() if k != 'messages'} == dict(self.fields, model=self.model)
                and [m['role'] for m in req['messages']] == ['system','user'], 'unexpected request')
        limit = self.fields['max_completion_tokens']
        data = json.dumps(req, ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode()
        require(len(data) <= 16384 and self.key.encode() not in data, 'unsafe request')
        # Conservative byte upper bound plus framing. Abort if provider accounting differs.
        reserve = cost(self.policy, 17000, limit)
        require(self.remaining >= reserve, 'hosted budget exhausted')
        self.remaining -= reserve
        result = exchange(ENDPOINT, self.key, data)
        require(result.get('model') == self.model, 'unexpected model version')
        usage = result.get('usage',{})
        p,c = usage.get('prompt_tokens'),usage.get('completion_tokens')
        require(type(p) is int and type(c) is int and 0 < p <= 17000 and 0 <= c <= limit,
                'unexpected token accounting')
        self.remaining += reserve - cost(self.policy,p,c)
        return result
