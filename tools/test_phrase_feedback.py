"""Regression checks for grading only. Fixtures use artificial tokens and no bank."""
import ast
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from check_choice_phrases import cases
from grade_phrase_feedback import agreed, fingerprint, main, read


class Grading(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.log = Path(temp.name) / "trial"
        self.marks = Path(temp.name) / "marks"
        self.rows = [i for i, (shape, *_) in enumerate(cases()) if shape in ("direct", "follow", "repair")]
        lines = [f"pick {i} 0 1" for i in self.rows]
        # Three histories can share a candidate. Review once, count per request.
        for i in self.rows[:3]:
            lines.append(f"{i} 1 ('river', 'sea') 'alpha'")
        lines.append("0 0 ('river', 'sea') 'beta'")
        lines.append("1 0 ('river', 'sea') 'gamma'")
        lines.append(str(dict(requests=96, controls=64, before=2, after=3)))
        self.data = "\n".join(lines)
        self.log.write_text(self.data)
        drafts, _ = read(self.log)
        self.key = fingerprint(sorted(set(drafts.values())))
        self.marks.write_text(json.dumps(dict(panel=self.key, reviews=[["yes", "no", "uncertain"]] * 2)))

    def score(self):
        output = StringIO()
        with redirect_stdout(output):
            main([self.log], self.marks)
        return ast.literal_eval(output.getvalue())

    def test_grades_each_history_once(self):
        score = self.score()
        self.assertEqual((score["available"], score["before"], score["after"]), (3, 0, 3))
        self.assertEqual((score["ambiguous_before"], score["lost"], score["gained"]), (1, 0, 3))

    def test_changed_drafts_and_incomplete_logs_fail_closed(self):
        for altered in [self.data.replace("alpha", "omega"), self.data.splitlines()[0],
                        self.data + "\npick 1 0 1", self.data.replace("pick 0", "pick 1"),
                        self.data.replace("'river'", "'stone'"), self.data.replace("'before': 2", "'before': 0")]:
            self.log.write_text(altered)
            with self.assertRaises(AssertionError):
                self.score()

    def test_disagreement_never_counts_as_a_selection(self):
        reviews = [["yes", "yes", "no", "uncertain"], ["no", "yes", "no", "yes"]]
        expected = ["uncertain", "yes", "no", "uncertain"]
        self.assertEqual(agreed(reviews, 4), expected)
        self.assertEqual(agreed(reviews[::-1], 4), expected)
        for malformed in [reviews[:1], [reviews[0], []], reviews * 2]:
            with self.assertRaises(AssertionError):
                agreed(malformed, 4)

    def test_invalid_review_is_rejected(self):
        for grades in [["yes"], ["yes", "no", "unknown"], ["yes"] * 4]:
            self.marks.write_text(json.dumps(dict(panel=self.key, reviews=[grades] * 2)))
            with self.assertRaises(AssertionError):
                self.score()


if __name__ == "__main__":
    unittest.main()
