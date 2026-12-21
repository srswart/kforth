"""Additional public controls for privacy, caps, oracle order and offline replay."""
import copy
import json
import unittest

from test_trial import CONTROL, reply
from trial import Runner, run, replay


class Boundaries(unittest.TestCase):
    def setUp(self):
        self.engine=Runner()

    def tearDown(self):
        self.engine.close()

    def test_matched(self):
        def never(req):
            self.fail("HTTP after successful enumeration")
        for condition in ['A','D']:
            row=run(self.engine, CONTROL, condition, 'fixture', never)
            self.assertEqual(row['score'],'solved')
            self.assertEqual(row['calls'],[])
            replay(self.engine,CONTROL,row)
        for condition, n in [('B',1),('C',2)]:
            def propose(req):
                repair=json.loads(req['messages'][1]['content'])['repair']
                return reply('1+' if repair else 'drop')
            row=run(self.engine, CONTROL, condition, 'fixture', propose)
            self.assertEqual(len(row['calls']), n)
            self.assertEqual(row['score'],'exhausted' if n==1 else 'solved')
            replay(self.engine,CONTROL,row)

    def test_faults(self):
        for fault,status in [(None,'infrastructure'),({},'no_answer'),
                             (reply('1+\n1+'),'no_answer'),
                             ({'choices':[{'message':{'refusal':'no'}}]},'refusal')]:
            row=run(self.engine,CONTROL,'C','fixture',lambda req:fault)
            self.assertEqual(row['score'],status)
            self.assertIsNone(row['winner'])
            replay(self.engine,CONTROL,row)

    def test_hidden_failure_and_leaked_oracle(self):
        task=dict(CONTROL, source='goal: adjust ( i32 -- i32 ) using: drop 1+ T{ 0 adjust -> 1 }T T{ 774123 adjust -> 774124 }T T{ 0 adjust -> 1 }T ;',
                  oracle=CONTROL['oracle']+' ( ORACLE_CANARY )')
        def propose(req):
            data=json.loads(req['messages'][1]['content'])
            self.assertNotIn('77412',str(req))
            self.assertNotIn('ORACLE_CANARY',str(req))
            if data['repair']:
                self.assertEqual(data['repair'],['drop 1','Withheld'])
                return reply('1+')
            return reply('drop 1')
        result=run(self.engine,task,'C','fixture',propose)
        self.assertEqual(result['score'],'solved')
        replay(self.engine,task,result)
        tampered=copy.deepcopy(result)
        tampered['calls'][0]['prompt']=json.dumps({'oracle':'ORACLE_CANARY'})
        with self.assertRaises(ValueError):
            replay(self.engine,task,tampered)
        # A failed comparison must not leave the pipe waiting for a reply.
        replay(self.engine,task,result)

    def test_gate_is_weaker_than_oracle(self):
        # Both bodies pass the examples. A later, better answer must remain unseen.
        chosen=run(self.engine,CONTROL,'C','fixture',lambda req:reply('drop 1'))
        self.assertEqual(chosen['score'],'false_accept')
        self.assertEqual(len(chosen['calls']),1)
        swapped=copy.deepcopy(chosen)
        swapped['calls'].append(dict(chosen['calls'][0],response=reply('1+')))
        with self.assertRaises(ValueError):
            replay(self.engine,CONTROL,swapped)

if __name__=='__main__':
    unittest.main()
