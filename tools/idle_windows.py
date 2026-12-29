"""Compare complete triple evidence windows without emitting or training on text."""
from collections import Counter
from pathlib import Path
import sys


def compare(lines, cutoff, size=1000):
    rows = []
    for line in lines:
        f = line.rstrip("\n").split("\t")
        if len(f) != 14 or not f[0].isdigit() or int(f[0]) > cutoff:
            continue
        path, words, triples = f[3].split(), f[4].split(), f[13].split()
        if f[5] not in {"explore", "thread", "recent", "revisit"}:
            continue
        if len(path) != 3 or len(words) < 3 or len(triples) != len(words)-2:
            continue
        if not all(t.isdecimal() for t in triples):
            continue
        rows.append((int(f[0]), tuple(path), tuple(words), "0" in triples, f[5]))
    rows.sort(key=lambda r: r[0])
    if size < 1 or len(rows) < size * 2:
        raise ValueError("Need two disjoint windows")

    def measure(sample):
        c = Counter()
        for _, path, words, missing, origin in sample:
            c.update(rows=1, words=len(words), unseen=int(missing),
                     at_seven=int(len(words) == 7),
                     both=int(path[0] in words and path[-1] in words))
            c[origin] += 1
        c["distinct"] = len({r[2] for r in sample})
        c["routes"] = len({r[1] for r in sample})
        return dict(c)

    first, last = rows[:size], rows[-size:]
    # Match the same route once per window so a loop cannot dominate.
    a, b = ({r[1]: r for r in reversed(group)} for group in (first, last))
    shared = a.keys() & b.keys()
    def changes(keys):
        return dict(routes=len(keys),
                    gained_gap=sum(not a[k][3] and b[k][3] for k in keys),
                    lost_gap=sum(a[k][3] and not b[k][3] for k in keys),
                    both_gap=sum(a[k][3] and b[k][3] for k in keys))

    return dict(changes=changes(shared),
                same_length_origin=changes([k for k in shared if len(a[k][2]) == len(b[k][2])
                                            and a[k][4] == b[k][4]]),
                matched_first=measure([a[k] for k in shared]),
                matched_last=measure([b[k] for k in shared]),
                unchanged=sum(a[k][2] == b[k][2] for k in shared),
                first=measure(first), last=measure(last), all=measure(rows),
                shared_routes=len(shared),
                shared_wordings=len({r[2] for r in first} & {r[2] for r in last}))


if __name__ == "__main__":
    with Path(sys.argv[1]).open() as stream:
        print(compare(stream, int(sys.argv[2])))
