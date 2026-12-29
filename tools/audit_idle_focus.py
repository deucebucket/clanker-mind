"""Read the public output journal offline. Report aggregates, never train on it."""
from collections import Counter, defaultdict
from pathlib import Path
import sys


def audit(lines):
    stats = defaultdict(Counter)
    paths = defaultdict(set)
    for raw in lines:
        fields = raw.rstrip("\n").split("\t")
        if len(fields) != 14 or fields[1] == "review":
            continue
        source, target = fields[3].split(), fields[4].split()
        counts = fields[13].split()
        if len(source) != 3 or len(target) < 2 or len(counts) != len(target)-2:
            continue
        origin = fields[5]
        if origin not in {"explore", "thread", "revisit", "recent"}:
            continue
        overlap = [w in target for w in source]
        kind = "dream" if origin in {"revisit","recent"} else "awake"
        new = tuple(source) not in paths[tuple(target)]
        paths[tuple(target)].add(tuple(source))
        groups = ["all", kind, "inferred" if int(fields[2]) else "fallback", fields[12]]
        if new:
            groups.append("unique_path_and_line")
        for group in groups:
            c = stats[group]
            c.update(rows=1, only_end=int(overlap == [False, False, True]),
                     both_ends=int(overlap[0] and overlap[2]), multiple=int(sum(overlap)>=2),
                     known_short=int(len(target)<=3 and "0" not in counts),
                     missing_triple=int("0" in counts))
    print("distinct lines",len(paths),"from multiple paths",sum(len(p)>1 for p in paths.values()))
    for group, counts in stats.items():
        print(group,dict(counts))


if __name__ == "__main__":
    with Path(sys.argv[1]).open() as stream:
        audit(stream)
