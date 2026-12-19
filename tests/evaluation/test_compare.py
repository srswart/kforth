"""Public controls for Phase 14A. No model or private trial files needed."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from compare import ARMS, HERE, InvalidRun, Sandbox, collect, condition, primer, prompts, replay, summarize, verify_set
from trial import digest, encode, save_or_compare


def load(name):
    return json.loads((HERE / name).read_text())


class Comparison(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.vm = Sandbox()
        cls.baseline = load("protocol.json")
        cls.config = load("comparison.json")
        cls.records = load("controls.json")[:4]

    def test_teaching_examples_are_executable(self):
        examples = load("primer.json")
        self.assertIn("Final stack: [42, -7]", primer(self.vm, examples))
        for i, field, wrong in [(0, "stack", [42, 7]), (2, "error", "ok"), (-1, "output", "A ")]:
            with self.subTest(i=i), self.assertRaises(InvalidRun):
                primer(self.vm, [dict(examples[i], **{field: wrong})])

    def test_only_intended_factors_change(self):
        lesson = primer(self.vm, load("primer.json"))
        a, b, c, d = [condition(self.baseline, self.config, lesson, arm) for arm in ARMS]
        self.assertEqual(a, self.baseline)
        self.assertEqual(b["system"], d["system"])
        self.assertEqual(b["system"], a["system"] + "\n\n" + lesson)
        self.assertEqual(a["system"], c["system"])
        self.assertEqual(a["model"], b["model"])
        self.assertEqual(c["model"], d["model"])
        changed = {k for k in a["model"] if a["model"][k] != c["model"][k]}
        self.assertEqual(changed, {"name", "weights", "sha256"})
        questions = prompts(self.records, a)
        self.assertEqual(questions, prompts(self.records, d))
        for text in questions.values():
            self.assertNotIn("λx", text)
            self.assertNotIn("77 3 5", text)

    def test_invalid_tasks(self):
        r = self.records[2]
        repair = dict(r, task=dict(r["task"], source=r["key"]["reference"]))
        with self.assertRaisesRegex(InvalidRun, "already passes"):
            verify_set(self.vm, [*self.records[:2], repair, self.records[3]], 1)
        with self.assertRaisesRegex(InvalidRun, "duplicate"):
            verify_set(self.vm, [*self.records, r], 1)

    def test_equal_totals_can_hide_two_changes(self):
        left = ["[8,7]", "copy", "", ""]
        right = ["[7]", "loan", "", ""]
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            for arm, answers in zip(ARMS, [left, right, left, right]):
                it = iter(answers)
                collect(prompts(self.records, self.baseline), arm, lambda _: (next(it), "stop"),
                        root / (arm + ".jsonl"))
            rows = replay(self.vm, self.records, self.baseline, root)
            total = summarize(self.records, rows)["overall"]
            self.assertEqual(total["pairs"]["lesson_small"], dict(gained=1, lost=1, both=0, neither=2))
            self.assertEqual(total["pairs"]["size_lesson"], dict(gained=0, lost=0, both=1, neither=3))
            self.assertEqual(total["arms"]["small"]["failures"]["missing"], 2)
            log = root / "large.jsonl"
            lines = log.read_text().splitlines()
            for bad in [lines[1:], lines + [lines[0]], [lines[0], *lines[:-1]],
                        [lines[0].replace("Predict", "Explain"), *lines[1:]]]:
                log.write_text("\n".join(bad))
                with self.assertRaises(InvalidRun):
                    replay(self.vm, self.records, self.baseline, root)

    def test_changed_seal(self):
        with TemporaryDirectory() as tmp:
            p = Path(tmp) / "seal"
            save_or_compare(p, digest(encode(self.config)), True)
            with self.assertRaises(InvalidRun):
                save_or_compare(p, digest(encode(dict(self.config, per_skill=2))), False)


if __name__ == "__main__":
    unittest.main()
