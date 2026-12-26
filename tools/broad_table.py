#!/usr/bin/env python3
"""Put runs of the broad test side by side, on every kind of remark.

    python3 tools/broad_table.py broad.tsv heard.txt before.out after.out

The first run is given as how often the reply somebody really got comes out on
top of ten (by chance 10%). The others as points above or below it, on the
same remarks, with one standard error.
"""
import re
import sys
from collections import Counter

KINDS = [
    ("all", lambda r: True),
    ("rarest word never met", lambda r: r["met"] == 0),
    ("  met 1 to 4", lambda r: 1 <= r["met"] <= 4),
    ("  met 5 to 49", lambda r: 5 <= r["met"] <= 49),
    ("  met 50 to 499", lambda r: 50 <= r["met"] <= 499),
    ("  met 500 or more", lambda r: r["met"] >= 500),
    ("question", lambda r: "?" in r["said"]),
    ("two questions", lambda r: r["said"].count("?") > 1),
    ("no question", lambda r: "?" not in r["said"]),
    ("greeting", lambda r: re.match(r"(hi|hey|hello|good (morning|evening))\b", r["said"].lower())),
    ("names somebody", lambda r: re.search(r"[a-z,] [A-Z][a-z]{2,}", r["said"])),
    ("feels bad", lambda r: r["felt"] < 100),
    ("feels even", lambda r: 100 <= r["felt"] <= 156),
    ("feels good", lambda r: r["felt"] > 156),
    ("1 to 3 words", lambda r: r["long"] < 4),
    ("4 to 12 words", lambda r: 4 <= r["long"] <= 12),
    ("13 words or more", lambda r: r["long"] > 12),
    ("first remark", lambda r: r["place"] == 1),
    ("later in the talk", lambda r: r["place"] > 1),
]
NOT_HERE = "Not covered: which words are picked, the mind's own drafts, whole replies read blind, a change of subject, copying, speed."


def words(line):
    return re.findall(r"[a-z0-9]+(?:'[a-z]+)*", line.lower().replace("\u2019", "'"))


def spread(values):
    n = len(values)
    mean = sum(values) / n
    return 100 * mean, 100 * (sum((v - mean) ** 2 for v in values) / n / n) ** 0.5


def main():
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    met = Counter(w for line in open(sys.argv[2], encoding="utf-8") for w in set(words(line)))
    rows = []
    for line in open(sys.argv[1], encoding="utf-8"):
        source, place, _, said, *_ = line.rstrip("\n").split("\t")
        ws = words(said)
        rows.append({"source": source, "place": int(place), "said": said, "long": len(ws),
                     "met": min((met[w] for w in ws), default=0)})
    runs = []
    for path in sys.argv[3:]:
        hits = []
        for row, line in zip(rows, open(path, encoding="utf-8"), strict=True):
            felt, *replies = line.rstrip("\n").split("\t")
            row["felt"] = int(float(felt))
            real, *others = (float(r.split(";")[0]) for r in replies)
            hits.append(float(all(real > other for other in others)))
        runs.append(hits)
    kinds = KINDS[:1] + [(f"from {s}", lambda r, s=s: r["source"] == s)
                         for s in dict.fromkeys(r["source"] for r in rows)] + KINDS[1:]
    print(f"{'':24}{'remarks':>8}" + "".join(f"{p.rsplit('/', 1)[-1][:16]:>18}" for p in sys.argv[3:]))
    for name, is_kind in kinds:
        at = [i for i, r in enumerate(rows) if is_kind(r)]
        if not at:
            print(f"{name:24}{0:8}  none in this set")
            continue
        cells = ["{:10.1f}% ±{:4.1f}".format(*spread([runs[0][i] for i in at]))]
        cells += ["{:+11.1f} ±{:4.1f}".format(*spread([run[i] - runs[0][i] for i in at])) for run in runs[1:]]
        print(f"{name:24}{len(at):8}" + "".join(f"{c:>18}" for c in cells))
    print("\n" + NOT_HERE)


if __name__ == "__main__":
    main()
