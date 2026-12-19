import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from score import HERE, InvalidRun, Limit, Sandbox, controls, score, validate
from trial import collect, feedback, replay, save_or_compare, totals


class Evaluation(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.vm = Sandbox()
        cls.public = json.loads((HERE / "controls.json").read_text())

    def test_controls_and_first_failure(self):
        results = controls(self.vm)
        self.assertEqual(len(results), 17)
        reversal = results["reversed"]
        self.assertEqual(reversal["expected"]["stack"], [77, -16])
        self.assertEqual(reversal["observed"]["stack"], [77, 16])
        self.assertEqual(results["missing LF"]["differences"], ["output"])

    def test_isolation_and_limits(self):
        first = self.vm.session()
        first.submit(": trial ( -- i32 ) 1 ;", fresh=True)
        self.assertTrue(self.vm.session().submit("trial")["error"])
        with self.assertRaisesRegex(Limit, "source-limit"):
            first.submit("é" * 2049)
        with patch("score.REPLY", 1), self.assertRaisesRegex(Limit, "reply-limit"):
            first.submit("1")
        with patch("score.FUEL", 1), self.assertRaisesRegex(Limit, "timeout"):
            first.submit("1")

    def test_bad_key_and_malformed_prediction(self):
        bad = {"task": self.public[0]["task"], "key": {"answer": [7]}}
        with self.assertRaises(InvalidRun):
            validate(self.vm, [bad])
        for invalid in ["[8,7.0]", "[8,true]", "Answer [8,7]", "[8,7] [8,7]"]:
            self.assertEqual(score(self.vm, **bad, response=invalid)["reason"], "format")

    def test_pairing_without_hidden_feedback(self):
        records = [self.public[0], self.public[2]]
        task, key = records[1]["task"], records[1]["key"]
        self.assertIn("borrowed", feedback(self.vm, task, key["reference"].replace("len swap drop", "swap drop len")))
        with self.assertRaises(InvalidRun):
            feedback(self.vm, records[0]["task"], "[7]")
        cfg = {"instructions": {"trace": "JSON", "repair": "code"}, "review": "review"}
        answers = iter(["[8,7]", "", ": bytes ( String -- i32 ) drop 0 ;", "", key["reference"]])
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "log"
            collect(self.vm, records, cfg, lambda _: (next(answers), "stop"), path)
            lines = path.read_text().splitlines()
            for line in lines:
                prompt = json.loads(line)["prompt"]
                self.assertNotIn("λx", prompt)
                self.assertNotIn(key["reference"], prompt)
                if "Previous answer:" not in prompt:
                    self.assertNotIn("[8,7]", prompt)
            self.assertIn("Definition accepted", json.loads(lines[-1])["prompt"])
            result = totals(replay(self.vm, records, cfg, path))
            self.assertEqual(result["repair"]["first"]["compiled"], 1)
            self.assertEqual(result["repair"]["first"]["correct"], 0)
            self.assertEqual(result["repair"]["feedback"]["gains"], 1)
            self.assertEqual(result["trace"]["review"]["losses"], 1)
            path.write_text("\n".join(lines[:-1]))
            with self.assertRaisesRegex(InvalidRun, "Incomplete"):
                replay(self.vm, records, cfg, path)
            with self.assertRaises(InvalidRun):
                save_or_compare(path, result, False)


if __name__ == "__main__":
    unittest.main()
