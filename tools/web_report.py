"""Summarize web_trial CSVs. These are diagnostics, not blind judgments.

python3 tools/web_report.py full.csv small.csv
"""
import csv
import math
import json
import statistics
import sys
from collections import Counter


def paired(rows, metric):
    diff = Counter(int(r['new_'+metric])-int(r['old_'+metric]) for r in rows)
    wins, losses = diff[1], diff[-1]
    n = wins+losses
    # Exact two-sided paired sign test on discordant observations.
    p = min(1, 2*sum(math.comb(n,k) for k in range(min(wins,losses)+1))/(2**n))
    return f"{wins}/{losses} (p={p:.3g})"


def report(path, dashboard=False):
    with open(path, encoding="utf-8") as data:
        rows = list(csv.DictReader(data))
    if len(rows) != 5362 or any(int(r['row']) != i for i,r in enumerate(rows)):
        raise ValueError(f"{path}: expected 5362 consecutive rows")
    if {r["source"] for r in rows} != {"people","story"}:
        raise ValueError("unexpected development sources")
    if any(int(r["generated"]) != int(i % 10 == 0) for i,r in enumerate(rows)):
        raise ValueError("expected the same generation sample every tenth row")
    summary = {}
    if not dashboard:
        print(f"\n{path} · gains/losses against the reference reply")
        print("| Group | Cases | Order changed | Top 12 | First | Draft sets changed | Winners changed |")
        print("|---|---:|---:|---:|---:|---:|---:|")
    groups = {
        "All": lambda r: True,
        **{s:lambda r,s=s:r['source']==s for s in sorted({r['source'] for r in rows})},
        "Unseen":lambda r:int(r["least"])==0,
        "1–4":lambda r:1<=int(r["least"])<5,
        "5–49":lambda r:5<=int(r["least"])<50,
        "50–499":lambda r:50<=int(r["least"])<500,
        "500+":lambda r:int(r["least"])>=500,
        "Question":lambda r:r["question"]=="1",
        "Statement":lambda r:r["question"]=="0",
        "Low valence":lambda r:int(r["valence"])<100,
        "Middle valence":lambda r:100<=int(r["valence"])<=156,
        "High valence":lambda r:int(r["valence"])>156,
        "Short":lambda r:int(r["length"])<=3,
        "Medium":lambda r:4<=int(r["length"])<=12,
        "Long":lambda r:int(r["length"])>12,
        "First turn":lambda r:int(r["place"])==1,
        "Later":lambda r:int(r["place"])>1,
        "Fifth or later":lambda r:int(r["place"])>=5,
    }
    for name,test in groups.items():
        subset = [r for r in rows if test(r)]
        gen = [r for r in subset if r["generated"]=="1"]
        changed = sum(int(r['changed']) for r in subset)
        a,b = [sum(int(r[k]) for r in gen) for k in ('drafts_changed','winner_changed')]
        if dashboard:
            def counts(key):
                diff = Counter(int(r['new_'+key])-int(r['old_'+key]) for r in subset)
                return dict(before=sum(int(r['old_'+key]) for r in subset),
                            after=sum(int(r['new_'+key]) for r in subset),
                            gains=diff[1], losses=diff[-1])
            summary[name] = dict(cases=len(subset), order=changed,
                                 hit=counts("hit"), top=counts("top"),
                                 generated=len(gen), drafts=a, winners=b,
                                 lengths=[round(statistics.mean(float(r[k]) for r in gen),3)
                                          for k in ("old_len","new_len")] if gen else [])
            continue
        print(f"| {name} | {len(subset)} | {changed} | {paired(subset,'hit')} | {paired(subset,'top')} | {a}/{len(gen)} | {b}/{len(gen)} |")
    if dashboard:
        return summary
    for k in ["hit","top","len","ref","recites"]:
        vals = [statistics.mean(float(r[side+k]) for r in rows if r[side+k])
                for side in ['old_','new_']]
        print(f"\n{k} {vals[0]:.6f} → {vals[1]:.6f}")


if __name__=="__main__":
    if sys.argv[1:2]==["--dashboard"]:
        _,_,full,small,date=sys.argv
        print(json.dumps(dict(date=date,full=report(full,True),small=report(small,True)),indent=2))
    else:
        for name in sys.argv[1:]:
            report(name)
