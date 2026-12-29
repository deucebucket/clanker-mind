"""Evaluate state complements, their owners and incomplete or hypothetical tails."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_source_holdout import QUESTION


def cases():
    for word in ("happy", "sad", "worried", "angry", "grateful", "confident", "nervous", "relieved"):
        for suffix in ("the driver explained it", "the office called me", "they could drive home",
                       "we could see it", "the teacher checked the figures", "I could help"):
            for neg in (0, 1):
                claim = f"I felt {'not ' if neg else ''}{word}"
                expected = (word, neg, 1)
                for label, matrix, result in (
                    ("direct", "", expected), ("know", "I know ", expected),
                    ("tell", "I told him ", expected), ("other", "He said ", None),
                    ("conditional", "What if ", None), ("guess", "I guessed ", None),
                    ("negation", "I never said ", None), ("doubt", "I doubt ", None)):
                    yield label, [f"{matrix}{claim} {suffix}."], result
                yield "explicit", [f"{claim} that {suffix}."], expected
                yield "other_actor", [f"My friend felt {word} {suffix}."], None
                yield "retracted", [f"{claim} {suffix}. I withdraw my report."], None
                yield "question", [f"{claim} {suffix}?"], None
        for cut in ("the", "the teacher", "the teacher explained the", "we could", "I could not",
                    "the teacher seems", "he seems", "the driver seemed", "the teacher became",
                    "they become", "she becomes", "we might leave", "we would be", "I could help if"):
            yield "incomplete_or_conditional", [f"I felt {word} {cut}."], None


def main():
    path = Path(sys.argv[2])
    before = snapshot(path)
    if "--new" in sys.argv:
        from source_complements_new import cases as independent
        rows = [(name, history, expected) for name, history, expected, _ in independent()]
        assert len(rows) == 36 and sum(x is not None for _, _, x in rows) == 18
    else:
        rows = list(cases())
    script = "\n\n".join("\n".join(["~ " + s for s in history] + [QUESTION])
                         for _, history, _ in rows)
    cmd = sys.argv[1:4] + ["roles", "reports", "--prefer-reports", "--read-only", "--audit-gap"]
    result = subprocess.run(cmd, input=script+"\n", capture_output=True, text=True, timeout=900, check=True)
    counts = Counter()
    for (name, history, expected), line in zip(rows, result.stdout.splitlines(), strict=True):
        record, _ = map(ast.literal_eval, line.split("\t"))
        actual = record if record[0] else None
        outcome = ("correct" if expected else "withheld") if actual == expected else (
            "wrong" if actual else "missing")
        counts[outcome] += 1
        if outcome in ("wrong", "missing"):
            counts[name, outcome] += 1
            if counts[name, outcome] == 1:
                print(name, outcome, history, actual)
    assert snapshot(path) == before
    print(len(rows), dict(counts))
    if "--strict" in sys.argv:
        assert not counts["wrong"]
        if "--new" in sys.argv:
            assert counts["correct"] >= 14 and counts["withheld"] == 18
        else:
            assert counts["correct"] == 384 and counts["withheld"] == 880


if __name__ == "__main__":
    main()
