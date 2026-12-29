"""Measure whether a review could even affect an earlier held-out decision."""
import json
from pathlib import Path
import sys

from check_phrase_feedback import reviewed
from choice_feedback import winner
from contrast_scope import Comparisons


def measure(source, target):
    original = json.loads(Path(source).read_text())
    other = json.loads(Path(target).read_text())
    assert original["version"] != other["version"]
    votes = reviewed(source)
    model = Comparisons(votes, {row["id"]: row for row in original["rows"] if row["learn"]})
    for bank in (original, other):
        for group in ("prior", "new", "direct"):
            rows = [r for r in bank["rows"] if r["group"] == group and not r["learn"]]
            assert len(rows) == (108 if group == "prior" else 32)
            eligible = changed = 0
            for row in rows:
                old = winner(row)
                pattern = tuple(row["drafts"][old]["features"])
                match = any(model.support.get((tuple(d["features"]), pattern), 0) > 0
                            for d in row["drafts"])
                new = model.select(row)
                assert match or old == new
                eligible += match
                changed += old != new
            print(bank["version"][:8], group, len(rows), eligible, changed)


if __name__ == "__main__":
    measure(*sys.argv[1:])
