"""Compare matched idle searches. Never print generated or private wording."""
from pathlib import Path
import sys
from report_windows import read
from report_budget import report


def compare(folder):
    banks = {k: read(folder / k) for k in ("full", "overlay", "small")}
    for name, a, b, old, new in [
        ("control resilience", "full", "overlay", 0, 0),
        ("trial resilience", "full", "overlay", 1, 1),
        ("full exposure", "full", "full", 0, 1),
        ("small exposure", "small", "small", 0, 1),
    ]:
        changed = mismatch = raw = replaced = recovered = lost = 0
        for t in range(8000):
            x, y = banks[a][t, old], banks[b][t, new]
            changed += x[0] != y[0]
            mismatch += x[:4] != y[:4]
            recovered += not x[0] and bool(y[0])
            lost += bool(x[0]) and not y[0]
            replaced += bool(x[0]) and bool(y[0]) and x[0].split()[0] != y[0].split()[0]
            left, right = x[4].split("|"), y[4].split("|")
            assert len(left) == len(right) == 3
            raw += sum(l != r for l, r in zip(left, right))
        print(name, "raw", raw, "winner", changed, "including evidence", mismatch,
              "anchor change", replaced, "recovered", recovered, "lost", lost)
        if a != b:
            assert not (raw or mismatch), "fresh overlay influenced settled selections"


if __name__ == "__main__":
    root = Path(sys.argv[1])
    compare(root)
    if len(sys.argv) > 2:
        report(root, *map(Path, sys.argv[2:]))
