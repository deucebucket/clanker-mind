"""Summarize book_gates runs. Count outcomes without exposing text."""
from ast import literal_eval
from collections import Counter,defaultdict
from pathlib import Path
import sys


def report(paths):
    totals=defaultdict(Counter)
    folds=defaultdict(list)
    for path in paths:
        seen=set()
        for line in path.read_text().splitlines():
            if ".words words " in line:
                arm=line.split()[0]
                print(path.name,line)
                seen.add(arm)
            if line.startswith("threshold "):
                level=int(line.split()[1])
                labels=line.split()[2].split(",")
                row=dict(zip(labels,literal_eval(line[line.index("["):]),strict=True))
                totals[arm,level].update(row)
                folds[arm,level].append(row["hit"])
        assert {"raw.words","trial.words"}<=seen
    for key,stats in sorted(totals.items()):
        assert len(folds[key])==len(paths)
        print(*key,dict(stats),folds[key])
    for (arm,level),row in totals.items():
        assert row["queries"]==totals[arm,8]["queries"]
        if arm=="trial.words":
            assert row["present"]==totals["raw.words",level]["present"]


if __name__=="__main__":
    report(list(map(Path,sys.argv[1:])))
