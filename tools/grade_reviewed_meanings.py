"""Blind the two banks and review arms before evaluating synthetic replies."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys

from check_reviewed_meanings import cases, words


def digest(row):
    return hashlib.sha256(json.dumps(row, ensure_ascii=True).encode()).hexdigest()


def collect(paths):
    histories = list(cases())
    sample = set()
    records = []
    for bank, path in enumerate(paths):
        rows = [json.loads(line) for line in Path(path).read_text().splitlines()
                if line.startswith("[")]
        assert len(rows) == len(histories)*2
        for n, (i, kind, arm, accepted, said, hits) in enumerate(rows):
            assert (i, arm) == divmod(n, 2)
            assert histories[i][0] == kind
            if kind == "other":
                continue
            _, _, markers, (first, _, question) = histories[i]
            fresh = markers - words(question)
            candidates = {(first, question, draft) for draft in hits}
            winner = first, question, said
            assert all(words(d) & markers for d in hits)
            sample.add(winner)
            sample.update(candidates)
            records.append(((bank, kind, arm), accepted, winner, candidates, fresh))
    return sorted(sample, key=digest), records


def main(small, large, *reviews):
    sample, records = collect((small, large))
    if not reviews:
        print(digest(sample))
        for i, row in enumerate(sample):
            print(i, *row, sep="\t")
        return
    judgments = []
    for file in reviews:
        signature, *results = Path(file).read_text().splitlines()
        assert signature == digest(sample)
        marks = "".join(results)
        assert len(marks) == len(sample) and set(marks) <= set("ynu")
        judgments.append(dict(zip(sample, marks, strict=True)))
    def grade(row):
        votes = {review[row] for review in judgments}
        return next(iter(votes)) if len(votes) == 1 else "u"
    counts = {}
    for key, accepted, winner, candidates, fresh in records:
        verdict = grade(winner)
        counts.setdefault(key, Counter()).update(
            rows=1, accepted=accepted, fresh_available=bool(fresh),
            new_marker=bool(fresh & words(winner[-1])),
            pool_new=any(fresh & words(row[-1]) for row in candidates),
            useful=verdict=="y", uncertain=verdict=="u",
            useful_among_hits=any(grade(row)=="y" for row in candidates))
    print(len(sample), Counter(grade(row) for row in sample))
    for key, values in counts.items():
        print(*key, dict(values))


if __name__ == "__main__":
    main(*sys.argv[1:])
