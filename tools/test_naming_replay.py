"""Arithmetic and failure checks for fixed-pool score removal."""
import unittest
from collections import Counter, defaultdict

from check_reverse_naming import replay, score


def draft(*parts):
    row = [(str(i), x) for i, x in enumerate([*parts]+[0.]*(14-len(parts)))]
    return score(row, ()), row


class Replay(unittest.TestCase):
    def test_every_single_and_pair_and_third_place_winner(self):
        for first in range(14):
            for second in range(first+1, 14):
                other = next(j for j in range(14) if j not in (first, second))
                matrix = [[0.]*14 for _ in range(3)]
                matrix[0][first], matrix[1][second], matrix[2][other] = 4., 3., 2.
                effects = defaultdict(Counter)
                replay([draft(*v) for v in matrix], ["a", "b", "c"], "a", "c", "c", effects)
                self.assertEqual(len(effects), 105)
                self.assertEqual([pair for pair in effects if effects[pair]["recovered"]],
                                 [(str(first), str(second))])

    def test_last_tie_signed_zero_and_failed_baseline(self):
        pool = ["one", "two"]
        replay([draft(2.), draft(2.)], pool, "two", "two", "two", defaultdict(Counter))
        negative = (-0., [(str(i), -0.) for i in range(14)])
        replay([draft(), negative], pool, "one", "one", "one", defaultdict(Counter))
        for rows in [[draft(1.), draft(2.)], [(1., draft()[1]), draft()], [draft(float(1.))]]:
            with self.assertRaises(AssertionError):
                replay(rows, pool, "one", "two", "two", defaultdict(Counter))

    def test_wrong_suggestion_and_loss(self):
        for expected, field in [("two", "lost"), ("one", "false")]:
            stats = defaultdict(Counter)
            winner = "two" if field == "lost" else "one"
            rows = [draft(0., 2.), draft(3.)] if field == "lost" else [draft(3.), draft(0., 2.)]
            replay(rows, ["one", "two"], winner, "two", expected, stats)
            self.assertEqual(stats[("0",)][field], 1)
            self.assertEqual(stats[("0",)]["recovered"], 0)


if __name__ == "__main__":
    unittest.main()
