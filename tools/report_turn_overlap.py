"""Measure overlap from a disposable check_report_turns run. Print counts only."""
from collections import Counter
from pathlib import Path
import re
import sys


def words(text):
    return " ".join(re.findall(r"[\w]+(?:'[\w]+)*", text.lower().replace("’", "'")))


def main(log, dialogue, *books):
    groups = {"aligned": Counter(), "other": Counter()}
    for row in log.read_text().splitlines():
        if not row.startswith("("):
            continue
        expected, record, reply = row.split(") ", 2)
        predicate = expected.split("'")[1]
        tokens = words(reply).split()
        key = ("aligned" if tokens and tokens[-1] == predicate and tokens.count("you") == 2
               and (("not" in tokens or "weren't" in tokens) == ("True" in expected)) else "other")
        groups[key][words(reply)] += 1
    assert sum(c.total() for c in groups.values()) == 48
    targets = set().union(*groups.values())
    assert "" not in targets
    search = re.compile(r"(?=(?<!\w)(" + "|".join(map(re.escape, sorted(targets, key=len, reverse=True))) + r")(?!\w))")
    matched = set()
    for source in (dialogue, *books):
        for unit in source.read_text().split("\n" if source == dialogue else "\n\n"):
            line = words(unit)
            if search.search(line):
                matched.update(t for t in targets if " "+t+" " in " "+line+" ")
    for name, rows in groups.items():
        print(name, "count", rows.total(), "distinct", len(rows),
              "contiguous", sum(rows[t] for t in matched),
              "tough", sum(n for t, n in rows.items() if "tough" in t.split()))


if __name__ == "__main__":
    main(*map(Path, sys.argv[1:]))
