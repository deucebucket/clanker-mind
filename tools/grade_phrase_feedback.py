"""Hide scores and winners while reviewing synthetic options. Never train from this audit."""
import ast
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys

from check_choice_phrases import cases


def read(log):
    rows = list(cases())
    drafts = {}
    picks = {}
    total = None
    for line in Path(log).read_text().splitlines():
        assert total is None, "trailing records after final counts"
        if line.startswith("{"):
            total = ast.literal_eval(line)
            assert total["requests"] == 96 and total["controls"] == 64
        elif line.startswith("pick "):
            i, old, new = map(int, line.split()[1:])
            assert i not in picks
            picks[i] = old, new
        else:
            i, j, rest = line.split(" ", 2)
            pair, text = rest.split(") ", 1)
            row, index = int(i), int(j)
            assert rows[row][2] == ast.literal_eval(pair + ")")
            question = rows[row][-1][-1].lower().rstrip("?")
            # All eight topics use two alternatives beginning with "the".
            options = question.split(", ")[-1].split("? ")[-1]
            assert options.startswith("the ") and " or the " in options
            assert (row, index) not in drafts
            drafts[row, index] = options, ast.literal_eval(text)
    assert total is not None and {row for row, _ in drafts} <= set(picks)
    assert set(picks) == {i for i, (shape, *_) in enumerate(rows) if shape not in ("report", "decline")}
    assert sum((i, old) in drafts for i, (old, _) in picks.items()) == total["before"]
    assert sum((i, new) in drafts for i, (_, new) in picks.items()) == total["after"]
    return drafts, picks


def fingerprint(entries):
    return hashlib.sha256(json.dumps(entries, ensure_ascii=True).encode()).hexdigest()


def agreed(reviews, size):
    assert len(reviews) == 2
    assert all(len(row) == size and all(mark in ("yes", "no", "uncertain") for mark in row)
               for row in reviews)
    return [a if a == b else "uncertain" for a, b in zip(*reviews)]


def main(logs, ratings):
    banks = [read(log) for log in logs]
    entries = sorted({pair for drafts, _ in banks for pair in drafts.values()})
    ids = {pair: i for i, pair in enumerate(entries, 1)}
    if not ratings:
        for pair, i in ids.items():
            print(i, *pair, sep="\t")
        return
    review = json.loads(Path(ratings).read_text())
    assert review["panel"] == fingerprint(entries), "different drafts or ordering"
    marks = agreed(review["reviews"], len(entries))
    for drafts, picks in banks:
        counts = Counter()
        for row, (old, new) in picks.items():
            def grade(j):
                entry = drafts.get((row, j))
                return marks[ids[entry]-1] if entry else "no"
            pool = {grade(j) for i, j in drafts if i == row}
            counts.update(available="yes" in pool, possible=bool(pool & {"yes", "uncertain"}),
                          before=grade(old) == "yes", after=grade(new) == "yes",
                          ambiguous_before=grade(old) == "uncertain",
                          ambiguous_after=grade(new) == "uncertain",
                          lost=grade(old) == "yes" and grade(new) != "yes",
                          gained=grade(old) != "yes" and grade(new) == "yes")
        print(dict(counts))


if __name__ == "__main__":
    main(sys.argv[1:3], sys.argv[3] if len(sys.argv) == 4 else None)
