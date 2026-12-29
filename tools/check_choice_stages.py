"""Does a referred option even reach the eight voice seeds? Frozen trials only."""
import ast
import os
from pathlib import Path
import shlex
import subprocess
import sys

from check_choice_agreement import probes, mentions
from check_report_paths import snapshot


def main():
    rows=[(pair[::-1] if rev else pair,h,q) for pair,rev,_,direct,h,q in probes() if not direct]
    bank=Path(sys.argv[2])
    before=snapshot(bank)
    prior=Path(sys.argv[4]).read_text().splitlines()
    assert len(rows)==144 and prior[-1].startswith("controls 15 changed")
    result=subprocess.run(sys.argv[1:4]+["roles","choices","--carry-options"],
        env=dict(os.environ, CLANKER_TRACE_OPTIONS="1"),
        input="\n\n".join(h+"\n"+q for _,h,q in rows)+"\n",
        text=True,capture_output=True,check=True,timeout=1800)
    assert snapshot(bank)==before
    stages=[list(map(int,line.split()[1:])) for line in result.stderr.splitlines()
            if line.startswith("option-stages ")]
    assert len(stages)==len(rows),len(stages)
    lines=iter(result.stdout.splitlines())
    for i,(pair,_,_) in enumerate(rows):
        next(lines)
        event,said,pool=map(ast.literal_eval,next(lines).split("\t"))
        assert event==(*pair,1) and said==shlex.split(prior[i])[-1]
        assert len(stages[i])==2
        for word in pair:
            stages[i][pair.index(word)] = (stages[i][pair.index(word)]<<2 |
                2*any(mentions(d[0],[word]) for d in pool) | bool(mentions(said,[word])))
    assert next(lines,None) is None
    for i,label in enumerate(("known","pull","content","positive","seed","voice","pool","winner")):
        print(label,sum(bool(n & (128>>i)) for row in stages for n in row),
              sum(any(n & (128>>i) for n in row) for row in stages))
    print("joint",sorted((n,sum(row.count(n) for row in stages)) for n in set(sum(stages,[]))))


if __name__=="__main__":
    main()
