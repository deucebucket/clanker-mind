"""Development contrasts for re-evaluating a report. No voice or learning."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_source_holdout import EMOTIONS, QUESTION, score


def cases():
    for i, old in enumerate(EMOTIONS):
        new = EMOTIONS[(i + 5) % len(EMOTIONS)]
        prior = (old, 0, 1)
        first = f"I felt {old}."
        for lead in ("No, that is not quite it", "What I said wasn't accurate",
                     "My report was incorrect", "Actually, this isn't exactly right"):
            for neg in (0, 1):
                replacement = f"I was {'not ' if neg else ''}{new}."
                for same in (True, False):
                    change = f"{lead}: {replacement}"
                    history = [first + " " + change] if same else [first, change]
                    yield "replace", history, (new, neg, len(history))
            yield "withdraw", [first, lead + "."], None
            yield "other_person", [first, lead + f": she was {new}."], None
            yield "question", [first, lead + "?"], prior
        for control in ("Her report was incorrect", "My answer wasn't wrong",
                        "What she said was not true", "My statement is accurate",
                        "The bill was incorrect", "If that is wrong",
                        "The driver thinks that was false"):
            yield "control", [first, f"{control}: I was {new}."], prior
        for distractor in ("My train was delayed.", "She felt tired.", "The price is ten dollars."):
            for verdict in ("That isn't right.", "That was wrong.", "It was incorrect."):
                for history in ([first, distractor + " " + verdict],
                                [first + " " + distractor, verdict],
                                [first + " " + distractor + " " + verdict],
                                [first, distractor, verdict]):
                    yield "intervening", history, prior


def main():
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    rows = list(cases())
    script = "\n\n".join("\n".join(["~ " + s for s in h] + [QUESTION]) for _, h, _ in rows)
    result = subprocess.run(sys.argv[1:4] + ["roles", "reports", "--reports",
                            "--prefer-reports", "--read-only"], input=script + "\n",
                            text=True, capture_output=True, check=True, timeout=900)
    counts = Counter()
    for (label, _, expected), line in zip(rows, result.stdout.splitlines(), strict=True):
        record, said, pool = map(ast.literal_eval, line.split("\t"))
        assert not said and not pool
        counts[label, score(record if record[0] else None, expected)] += 1
    assert before == snapshot(bank)
    print(len(rows), dict(counts))
    if "--strict" in sys.argv:
        assert all(s in ("correct", "correct_abstention") for _, s in counts)


if __name__ == "__main__":
    main()
