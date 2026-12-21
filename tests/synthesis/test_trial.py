import copy
import json
import unittest

from trial import Runner, decide, validate, replay, run, digest

CONTROL = dict(id='public',group='arithmetic',
    source='goal: adjust ( i32 -- i32 ) using: drop 1+ T{ 0 adjust -> 1 }T ;',
    oracle='test: separate T{ 37 adjust -> 38 }T T{ -6 adjust -> -5 }T ;',
    known='1+',mutant='drop 1')

def reply(text):
    return {"choices":[{"message":{"content":text},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":100,"completion_tokens":3}}

class Trial(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.engine=Runner()
    @classmethod
    def tearDownClass(cls):
        cls.engine.close()
    def sample(self,words):
        stream=iter(words)
        return run(self.engine,CONTROL,'C','fixture',lambda req:reply(next(stream)))
    def test_freeze(self):
        validate(self.engine,[CONTROL],[],control=True)
        with self.assertRaises(ValueError):
            validate(self.engine,[CONTROL],[])
        with self.assertRaises(ValueError):
            validate(self.engine,[dict(CONTROL,mutant='1+')],[],control=True)
        with self.assertRaises(ValueError):
            validate(self.engine,[CONTROL],[CONTROL['source']],control=True)
    def test_embedded_overlap(self):
        other = dict(CONTROL,source=CONTROL['source'].replace(' using:', '\n using:'))
        with self.assertRaisesRegex(ValueError, 'overlap'):
            validate(self.engine,[CONTROL],[json.dumps([{'source':other['source']}])],control=True)

    def test_oracle_and_integrity(self):
        bad=self.sample(['drop 1'])
        self.assertEqual(bad['score'],'false_accept')
        good=self.sample(['drop','1+'])
        self.assertEqual(good['score'],'solved')
        self.assertEqual(good['attempts'][0]['outcome'].split()[0],'Check')
        for row in [good,bad]:
            replay(self.engine,CONTROL,row)
        for key in ['attempt','tie','seed','leak','timing']:
            row=copy.deepcopy(good)
            if key=='attempt':row['attempts'].pop(0)
            if key=='tie':row['winner']='drop 1'
            if key=='seed':row['seed']=19
            if key=='leak':row['calls'][0]['prompt']=CONTROL['oracle']
            if key=='timing':del row['calls'][0]['elapsed_ns']
            with self.assertRaises(ValueError):
                replay(self.engine,CONTROL,row)
    def test_thresholds(self):
        self.assertEqual(decide(29,30,True),'go')
        for args in [(28,30,True),(29,31,True),(29,30,False),(0,0,True)]:
            self.assertNotEqual(decide(*args),'go')

if __name__ == "__main__":
    unittest.main()
