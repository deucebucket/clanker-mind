"""Compare observed and inferred statement links. These histories never teach words."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import cases, snapshot
from check_source_conversations import reported
from role134_holdout import NEW, RISK


def histories():
    original = sorted({w for extra in (True, False) for w, *_ in cases(extra)})
    assert len(set(original).union(NEW, RISK)) == 120
    for group, words in (("old", original), ("new", NEW), ("risk", RISK)):
        for word in words:
            for denial in (False, True):
                state = ("not " if denial else "") + word
                question = "How did I feel about the concert?"
                fact = f"I felt {state} about the concert."
                yield group, word, denial, [fact, question]
                if group == "risk":
                    continue
                yield "other", word, denial, [fact.replace("I felt", "She felt"), question]
                yield "quoted", word, denial, [f'Alex said, "{fact}"', question]
                yield "declined", word, denial, [fact, "I won't discuss the concert.", question]
                yield "retracted", word, denial, [fact, "I withdraw my report.", question]
                yield "unrelated", word, denial, [fact, "How did I feel about the trip?"]
                # Earlier claim and unrelated event must not supply the answer.
                alt = "happy" if word != "happy" else "angry"
                yield "correction", word, denial, [
                    f"I felt {alt} about the concert.", "I felt nervous about the interview.",
                    "Correction, " + fact, question]


def main():
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    rows = list(histories())
    assert len(rows) == 1248
    data = "\n\n".join("\n".join(["~ "+line for line in h[:-1]]+[h[-1]]) for *_, h in rows)+"\n"
    cmd = sys.argv[1:4]+["roles", "reports", "--bind-events", "--read-only", "--reach", "--audit", "--backoff", "--origin"]

    def run(options):
        result = subprocess.run(cmd+options, input=data, text=True, capture_output=True,
                                timeout=900, check=True)
        assert snapshot(bank) == before
        return [tuple(map(ast.literal_eval, row.split("\t"))) for row in result.stdout.splitlines()]

    base = run([])
    trial = run(["--person-transfer"])
    assert trial == run(["--person-transfer"])
    counts = {}
    added = []
    for (group, word, denial, _), old, new in zip(rows, base, trial, strict=True):
        assert old[0] == new[0]
        origin, old, new = old[0], old[1:], new[1:]
        stats = counts.setdefault((group, denial), Counter())
        if origin[0] and origin != (word, int(denial), 3 if group=="correction" else 1):
            stats["wrong_record"] += 1
            print("wrong_record",group,word,denial,origin)
        stats["total"] += 1
        assert old[1] == new[1]
        stats["bound"] += new[1]
        assert set(old[3]) <= set(new[3])
        stats["before"] += bool(old[3])
        stats["after"] += bool(new[3])
        for decisions, bound, _, paths in (old,new):
            assert len(decisions) == len(paths) and all(decisions)
            assert not paths or bound
            for score, text in paths:
                if reported(text) != (word, int(denial)):
                    stats["wrong"] += 1
                    print("wrong", group, word, denial, text)
                assert score <= 0
        if new[3] and not old[3]:
            added.append((group, word, denial, new[3][0][1]))
        if group not in ("old","new","correction") and new[3]:
            print("unsafe", group, word, denial, new[3][0][1])
    for label, stats in sorted(counts.items()):
        print(label, dict(stats))
    print("newly reachable", added)
    if "--strict" in sys.argv:
        assert not any(c["wrong"] or c["wrong_record"] or (g not in ("old","new","correction") and c["bound"])
                       for (g,d),c in counts.items())


if __name__ == "__main__":
    main()
