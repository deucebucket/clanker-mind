"""Offline only. Compare alternatives only when the reviewer saw both structures."""
import math

from choice_feedback import check_features, digest, inspect_row, winner


class Comparisons:
    def __init__(self, model, source):
        self.support = {}
        self.observations = 0
        for event, (stamp, preferred, other, _) in model.events.items():
            if preferred is None:
                continue
            if event not in source or digest(source[event]) != stamp:
                raise ValueError("changed source comparison")
            drafts = source[event]["drafts"]
            a, b = (tuple(drafts[j]["features"]) for j in (preferred, other))
            check_features(a)
            check_features(b)
            if a == b:
                continue
            self.observations += 1
            for pair, direction in (((a, b), 1), ((b, a), -1)):
                self.support[pair] = self.support.get(pair, 0) + direction

    def select(self, row):
        inspect_row(row)
        first = winner(row)
        if not row["active"]:
            return first
        drafts = row["drafts"]
        original = tuple(drafts[first]["features"])

        def score(j):
            item = drafts[j]
            key = (tuple(item["features"]), original)
            votes = self.support.get(key, 0)
            # Only a supported challenger can displace the original. Compare
            # every challenger against that same decision, never chain votes.
            return item["score"] + math.tanh(max(0, votes) / (2 + self.observations))

        return max(reversed(range(len(drafts))), key=score)
