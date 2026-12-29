"""Each of 256 structural patterns competes against all 256 alternatives."""
from copy import deepcopy
import unittest

from choice_feedback import Feedback
from contrast_scope import Comparisons
from test_choice_feedback import event, VERSION


class Scope(unittest.TestCase):
    def test_no_effect_outside_reviewed_pair(self):
        for original in range(256):
            source = event(original)
            votes = Feedback(VERSION)
            votes.review(VERSION, source, 1, 0)
            comparison = Comparisons(votes, {original: source})
            row = dict(id=5000, active=True, learn=False)
            for alternative in range(256):
                row["drafts"] = [event(alternative)["drafts"][0], source["drafts"][0]]
                self.assertEqual(comparison.select(row), int(alternative != 255-original))
                self.assertEqual(comparison.select(dict(row, active=False)), 1)

    def test_replacement_and_conflict(self):
        for idx in range(256):
            source = event(idx)
            second = dict(source, id=idx+256)
            records = {idx: source, idx+256: second}
            row = dict(id=5000, active=True, learn=False, drafts=source["drafts"][:2])
            model = Feedback(VERSION)
            for record, choice, other, expected in [
                (source, 0, 1, 0), (source, 1, 0, 1), (source, 0, 1, 0),
                (second, 1, 0, 1), (second, None, None, 0), (source, None, None, 1),
            ]:
                model.review(VERSION, record, choice, other)
                self.assertEqual(Comparisons(model, records).select(row), expected)

    def test_no_chain_and_no_stale_projection(self):
        a = event(5)
        b = dict(a, id=6)
        model = Feedback(VERSION)
        model.review(VERSION, a, 0, 1)
        model.review(VERSION, b, 1, 2)
        compare = Comparisons(model, {5: a, 6: b})
        self.assertEqual(compare.select(a), 1)
        damaged = deepcopy(b)
        damaged["drafts"][0]["features"][0] ^= 1
        with self.assertRaises(ValueError):
            Comparisons(model, {5: a, 6: damaged})
        with self.assertRaises(ValueError):
            Comparisons(model, {5: a})
        high = deepcopy(a)
        high["drafts"][2].update(score=1., parts=[1.] + [0.] * 13)
        self.assertEqual(compare.select(high), 2)


if __name__ == "__main__":
    unittest.main()
