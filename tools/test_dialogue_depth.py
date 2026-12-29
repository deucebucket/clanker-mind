import unittest
from itertools import product
from dialogue_depth import measure


class Depth(unittest.TestCase):
    def test_boundaries_openers_and_replies(self):
        self.assertFalse(measure(["", " \t"]))
        for n in (13, 23, 30, 50, 75, 100, 150, 200):
            for group in product((n - 1, n, n + 1), repeat=4):
                lines = ["w " * size for size in group]
                stats = measure(["", "w " * 301, " ", "", *lines, "\r\n", *lines])
                self.assertEqual(stats["groups"], 3)
                self.assertEqual(stats["singletons"], 1)
                self.assertEqual(stats["longest_reply"], max(group[1:]))
                self.assertEqual(
                    stats[f"replies_{n}_plus"], 2 * sum(x >= n for x in group[1:])
                )
                if n in (30, 50, 100):
                    self.assertEqual(
                        stats[f"four_turn_runs_{n}_plus"],
                        2 * int(all(x >= n for x in group)),
                    )
                    pairs = sum(group[i] >= n and group[i + 1] >= n for i in range(3))
                    self.assertEqual(stats[f"both_sides_{n}_plus"], 2 * pairs)


if __name__ == "__main__":
    unittest.main()
