"""Decision controls. These never read a private task or model."""
import json
import unittest
from report import aggregate, disposition, summarize, timing
from trial import GROUPS


def fake(i, correct=29, accepted=30):
    verdict = 'solved' if i < correct else 'false_accept' if i < accepted else 'exhausted'
    return dict(group=GROUPS[i//16], score=verdict, status='accepted' if i<accepted else verdict,
                elapsed_ns=12000, enum_ns=3000, enumerated=0,
                attempts=[dict(outcome='accepted' if i<accepted else 'Check · fail',
                               gate_ns=7000, body='DO_NOT_PUBLISH')],
                calls=[dict(elapsed_ns=4000, prompt='SECRET_ORACLE',
                            response=dict(usage=dict(prompt_tokens=11,completion_tokens=2)))])


class Report(unittest.TestCase):
    def test_rates(self):
        for accepted, expected in [(30,'go'),(31,'hold')]:
            rows = [fake(i,29,accepted) for i in range(48)]
            stats = aggregate(rows)
            self.assertEqual(stats['false_accept_risk'],(accepted-29)/accepted)
            self.assertEqual(stats['solve_rate'],29/48)
            self.assertEqual(disposition(stats,True), expected)
            self.assertEqual(disposition(stats,False),'indeterminate')
        empty=aggregate([fake(i,0,0) for i in range(48)])
        self.assertIsNone(empty['false_accept_risk'])
        self.assertEqual(disposition(empty,True),'indeterminate')

    def test_privacy_and_units(self):
        rows=[fake(i) for i in range(48)]
        result=summarize(rows)
        self.assertEqual(result['all']['gate_ms']['median'],0.007)
        self.assertEqual(result['all']['proposer_ms']['p95'],0.004)
        self.assertEqual(result['all']['candidates'],48)
        self.assertEqual(result['all']['completion_tokens'],96)
        self.assertNotIn('SECRET',json.dumps(result))
        self.assertNotIn('DO_NOT_PUBLISH',json.dumps(result))
        self.assertEqual(timing([]),None)
        self.assertEqual(result['groups']['ownership']['solved'],13)

    def test_incomplete_is_not_a_negative(self):
        for issue in ['infrastructure','unscorable','unsupported']:
            rows=[fake(i) for i in range(48)]
            if issue == 'unscorable':
                rows[-1]['attempts'][0]['outcome']='accepted'
            rows[-1].update(status='accepted' if issue=='unscorable' else issue,score=issue)
            self.assertEqual(disposition(aggregate(rows),True),'indeterminate')
        rows=[fake(i) for i in range(48)]
        del rows[1]['calls'][0]['response']['usage']
        with self.assertRaises(ValueError):
            aggregate(rows)
        with self.assertRaises(ValueError):
            summarize(rows[:20])


if __name__=='__main__':
    unittest.main()
