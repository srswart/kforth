"""Exercise a complete formal comparison with public stubs, never a live key."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import experiment
from hosted import NoRedirect, OpenAI, registration, validate_profiles
from report import publish
from test_trial import CONTROL, reply
from trial import digest, replay, Runner

MODEL = experiment.PROTOCOL['primary']


def approval(tasks):
    return dict(human_oracles=True, data_terms_approved=True, independent_review=True,
                reviewed=[digest(t) for t in tasks], max_usd=10,
                input_nusd=2000, output_nusd=8000, primary=MODEL)


def answer(req):
    return dict(reply('1+'), model=req['model'])


class Hosted(unittest.TestCase):
    def test_review(self):
        policy = approval([CONTROL])
        for key in ('reviewed', 'data_terms_approved', 'human_oracles', 'max_usd', 'primary'):
            with self.assertRaises(ValueError):
                registration(experiment.PROTOCOL, dict(policy, **{key:False}), [CONTROL])
        with self.assertRaises(ValueError):
            registration(experiment.PROTOCOL, policy, [dict(CONTROL,known='drop 1')])

    @patch('hosted.urllib.request.build_opener')
    def test_transport(self, connect):
        fields = dict(temperature=0, max_completion_tokens=48)
        client = OpenAI(approval([]), 'fixture-key', MODEL, fields)
        req = dict(model=MODEL, temperature=0, max_completion_tokens=48,
                   messages=[dict(role='system',content='test'),dict(role='user',content='{}')])
        response = connect.return_value.open.return_value.__enter__.return_value
        self.assertIsNone(NoRedirect().redirect_request(None, None, 307, '', {}, 'https://example.org'))
        response.status = 302
        with self.assertRaises(ValueError):
            client(req)
        self.assertEqual(connect.call_count, 1)
        response.status = 200
        response.read.return_value=json.dumps(answer(req)).encode()
        self.assertEqual(client(req), answer(req))
        response.read.return_value=json.dumps(dict(answer(req),leak='fixture-key')).encode()
        with self.assertRaises(ValueError):
            client(req)
        for bad in [dict(req,model='alias'),dict(req,max_completion_tokens=1000)]:
            with self.assertRaises(ValueError):
                client(bad)
        client.remaining = 1
        with self.assertRaises(ValueError):
            client(req)
        self.assertEqual(connect.call_count, 3)

    @patch('hosted.exchange')
    def test_registered_request_and_budget(self, exchange):
        fields = dict(max_completion_tokens=16, reasoning_effort='low')
        prices = dict(max_usd=1, input_nusd=100, output_nusd=300)
        client = OpenAI(prices, 'fixture-key', MODEL, fields)
        req = dict(fields, model=MODEL, messages=[dict(role='system',content='s'),dict(role='user',content='u')])
        exchange.return_value = answer(req)
        client.remaining = 17000*100 + 16*300 - 1
        with self.assertRaisesRegex(ValueError, 'budget exhausted'):
            client(req)
        exchange.assert_not_called()
        for changed in [dict(model='wrong'), dict(usage=dict(prompt_tokens=100,completion_tokens=17))]:
            client.remaining = 10**9
            exchange.return_value = dict(answer(req), **changed)
            with self.assertRaises(ValueError):
                client(req)
            self.assertEqual(client.remaining, 10**9 - (17000*100 + 16*300))

    def test_profile_boundaries(self):
        profiles = json.loads((experiment.HERE/'openai-profiles.json').read_text())
        self.assertEqual(validate_profiles(profiles, experiment.PROTOCOL)['primary'], MODEL)
        for fields in [dict(endpoint='https://example.org'), dict(max_completion_tokens=49),
                       dict(max_completion_tokens=True), dict(temperature=1)]:
            bad = dict(profiles, models=dict(profiles['models']))
            bad['models'][MODEL] = dict(bad['models'][MODEL], **fields)
            with self.assertRaises(ValueError):
                validate_profiles(bad, experiment.PROTOCOL)
        other = json.loads((experiment.HERE/'openai-exploratory.json').read_text())
        validate_profiles(other, experiment.PROTOCOL)
        with self.assertRaisesRegex(ValueError, 'exploratory'):
            registration(experiment.PROTOCOL, approval([]), [], other)

    def test_formal_matrix(self):
        pins = {name: digest(b'') for name in experiment.PROTOCOL['models']}
        patcher = patch.dict(experiment.PROTOCOL, models=pins)
        patcher.start()
        self.addCleanup(patcher.stop)
        runner = Runner()
        self.addCleanup(runner.close)
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
            root = Path(folder)
            tasks = []
            for i in range(48):
                name = 'example'+str(i)
                tasks.append(dict(CONTROL, id=name, group=('arithmetic','ownership','structure')[i//16],
                                  source=CONTROL['source'].replace('adjust',name),
                                  oracle=CONTROL['oracle'].replace('adjust',name)))
            (root/'tasks.json').write_text(json.dumps(tasks))
            profiles = json.loads((experiment.HERE/'openai-profiles.json').read_text())
            replacement = 'fixture-2026-01-02'
            profiles['primary'] = replacement
            del profiles['models'][MODEL]
            profiles['models'][replacement] = dict(max_completion_tokens=24, reasoning_effort='low')
            profiles['models']['Qwen3-0.6B']['max_completion_tokens'] = 16
            (root/'approval.json').write_text(json.dumps(dict(approval(tasks), primary=replacement)))
            empty = root/'excluded'
            empty.write_text('')
            with self.assertRaises(ValueError):
                experiment.freeze(root, runner, [empty]*3, formal=True, profiles=profiles)
            with patch('experiment.prior_digests',return_value={digest(b'')}):
                experiment.freeze(root, runner, [empty]*3, formal=True, profiles=profiles)
            seal = digest(json.loads((root/'freeze.json').read_text()))
            with patch('experiment.provider',return_value=answer), \
                 patch('experiment.OpenAI',return_value=answer) as remote, \
                 patch.dict('os.environ',OPENAI_API_KEY='fixture-key'):
                # Pin checks precede any provider invocation.
                with self.assertRaises(ValueError):
                    experiment.collect(root,runner,[empty]*2,'wrong')
                remote.assert_not_called()
                experiment.collect(root,runner,[empty]*2,seal)
                self.assertEqual(remote.call_count,1)
                self.assertEqual(remote.call_args.args[2:], (replacement, profiles['models'][replacement]))
                report = publish(root,seal,runner)
                self.assertEqual(report['protocol']['model_profiles'], profiles['models'])
                for name, fields in profiles['models'].items():
                    row = json.loads((root/f'{name}-B.jsonl').read_text().splitlines()[0])
                    prompt = json.loads(row['calls'][0]['prompt'])
                    self.assertEqual({k:v for k,v in prompt.items() if k != 'messages'}, dict(fields, model=name))
                    with self.assertRaisesRegex(ValueError, 'prompt mismatch'):
                        replay(runner, tasks[0], row, dict(fields, max_completion_tokens=7))
                self.assertEqual(report['observed'],480)
                self.assertEqual(report['decision'],'go')
                self.assertGreater(report['conditions'][replacement+'-B']['all']['provider_fee_usd'],0)
                self.assertNotIn('fixture-key',json.dumps(report))
                (root/'approval.json').write_text('{}')
                with self.assertRaises(ValueError):
                    publish(root,seal,runner)
