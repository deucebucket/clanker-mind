"""Test if reviewed word evidence can distinguish endorsement from mention.

Offline only. Only the two teaching turns are scored. No annotations,
questions or generated replies enter the score. The target is the
speaker's commitment to a proposed definition, never its truth or referent.
"""
from collections import Counter, defaultdict
from pathlib import Path
import re


def read(name):
    groups = defaultdict(dict)
    for line in Path(__file__).with_name(name).read_text().splitlines():
        role, term, pair, first, second, question = line.split("\t")
        concept = frozenset(word.strip().lower() for word in pair.split(","))
        assert len(concept) == 2 and role in {"ask", "hold"}
        assert role not in groups[concept] and question.strip()
        # No term substitution or marker removal. No special treatment of quotes.
        groups[concept][role] = (first, second)
    assert all(set(g) == {"ask", "hold"} for g in groups.values())
    return groups


def features(turns, positions):
    return {(i if positions else 0, word) for i, turn in enumerate(turns)
            for word in re.findall("[a-z]+(?:'[a-z]+)?", turn.lower().replace("’", "'"))}


def train(pairs, positions):
    # Each reviewed contrast can vote once per feature. Equal evidence cancels.
    votes = Counter()
    for pair in pairs:
        positive = features(pair["ask"], positions)
        negative = features(pair["hold"], positions)
        votes.update(positive - negative)
        votes.subtract(negative - positive)
    return {key: n for key, n in votes.items() if abs(n) >= 2}


def evaluate(train_set, test_set, positions):
    results = Counter()
    for key, pair in test_set.items():
        model = train((p for k, p in train_set.items() if k != key), positions)
        scores = {role: sum(model.get(f, 0) for f in features(turns, positions))
                  for role, turns in pair.items()}
        for role, score in scores.items():
            results[role, "positive" if score > 0 else "negative" if score < 0 else "unknown"] += 1
        results["ordered"] += scores["ask"] > scores["hold"]
    print("position" if positions else "pooled", len(test_set), dict(results))


if __name__ == "__main__":
    school = read("meaning_transfer.tsv")
    holdout = read("meaning_holdout.tsv")
    assert not school.keys() & holdout.keys()
    for positioned in (False, True):
        evaluate(school, school, positioned)
        evaluate(school, holdout, positioned)
