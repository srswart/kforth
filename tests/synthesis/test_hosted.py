"""Exercise a complete formal comparison with public stubs, never a live key."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import experiment
from hosted import OpenAI, registration
from report import publish
from test_trial import CONTROL, reply
from trial import digest, Runner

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

    @patch('hosted.http.client.HTTPSConnection')
    def test_transport(self, connect):
        client = OpenAI(approval([]), 'fixture-key')
        req = dict(model=MODEL, temperature=0, max_completion_tokens=48,
                   messages=[dict(role='system',content='test'),dict(role='user',content='{}')])
        response = connect.return_value.getresponse.return_value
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

    def test_formal_matrix(self):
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
            (root/'approval.json').write_text(json.dumps(approval(tasks)))
            empty = root/'excluded'
            empty.write_text('')
            with self.assertRaises(ValueError):
                experiment.freeze(root, runner, [empty]*3, formal=True)
            with patch('experiment.prior_digests',return_value={digest(b'')}):
                experiment.freeze(root, runner, [empty]*3, formal=True)
            seal = digest(json.loads((root/'freeze.json').read_text()))
            pins = dict(small=digest(b''),large=digest(b''))
            with patch.object(experiment,'MODELS',pins), patch('experiment.provider',return_value=answer), \
                 patch('experiment.OpenAI',return_value=answer) as remote, \
                 patch.dict('os.environ',OPENAI_API_KEY='fixture-key'):
                # Pin checks precede any provider invocation.
                with self.assertRaises(ValueError):
                    experiment.collect(root,runner,[empty]*2,'wrong')
                remote.assert_not_called()
                experiment.collect(root,runner,[empty]*2,seal)
                self.assertEqual(remote.call_count,1)
                report = publish(root,seal,runner)
                self.assertEqual(report['observed'],480)
                self.assertEqual(report['decision'],'go')
                self.assertGreater(report['conditions'][MODEL+'-B']['all']['provider_fee_usd'],0)
                self.assertNotIn('fixture-key',json.dumps(report))
                (root/'approval.json').write_text('{}')
                with self.assertRaises(ValueError):
                    publish(root,seal,runner)
