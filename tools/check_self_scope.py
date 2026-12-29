"""Measure the actual winner and the alternatives available for self questions."""
import ast
from collections import Counter,defaultdict
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot


def generated():
    for noun in ("bicycles","cars","boats","horses","birds","fish","guitars","pianos",
                 "books","paintings","plants","computers","phones","trucks","hats","watches"):
        for group,h,ask in (
            ("direct",[f"Do you have any {noun}?"],True),
            ("ownership",[f"Do you own {noun}?"],True),
            ("count",[f"How many {noun} do you have?"],True),
            ("follow",[f"I have three {noun}.",f"Do you have any {noun}?"],True),
            ("contrast",[f"My neighbor has two {noun}. Do you own any {noun}?"],True),
            ("reported",[f'Mara asked, "Do you have any {noun}?"'],False),
            ("third",[f"Does Kim have any {noun}?"],False),
            ("conditional",[f"If you had {noun}, would you share them?"],False),
            ("perfect",[f"Have you seen any {noun}?"],False),
            ("ability",[f"Do you have to pay for {noun}?"],False),
            ("interest",[f"Do you like {noun}?"],False),
            ("visitor",[f"I have two {noun}.",f"How many {noun} do I have?"],False),
        ):
            yield group,h,ask


def main():
    rows=list(generated())
    if "--blind" in sys.argv:
        from self_scope_blind import cases
        rows=list(cases())
        assert len(rows)==48 and sum(t for _,_,t in rows)==24
    else:
        assert len(rows)==192
    bank=Path(sys.argv[2])
    before=snapshot(bank)
    guard="--guard" in sys.argv
    args=sys.argv[1:4]+["roles","ownership" if guard else "choices"]
    if "--read-only" in sys.argv:
        assert guard
        args.append("--read-only")
    data="\n\n".join("\n".join(h) for _,h,_ in rows)+"\n"
    p=subprocess.run(args,input=data,text=True,capture_output=True,timeout=2400,check=True)
    assert before==snapshot(bank)
    it=iter(p.stdout.splitlines())
    totals=defaultdict(Counter)
    for i,(label,h,expected) in enumerate(rows):
        for _ in h:
            flags,said,pool=map(ast.literal_eval,next(it).split("\t"))
            if guard:
                active,allowed=flags
                assert len(allowed)==len(pool)
            else:
                active,allowed=0,[1]*len(pool)
            eligible=[d for d,ok in zip(pool,allowed) if ok]
            for d in pool:
                assert len(d[2])==14 and abs(sum(v for _,v in d[2])-d[1])<1e-8
            def top(ds):
                return max(reversed(ds),key=lambda d:d[1],default=("",0,[]))[0]
            assert said==top(eligible)
            if not active:
                assert said==top(pool)
        for key in ("asks" if expected else "control",label):
            totals[key].update(rows=1,active=active,changed=said!=top(pool),drafts=len(pool),
                               removed=len(pool)-len(eligible),silent=not said,copied=said in h)
        print(i,label,int(expected),active,len(pool),len(eligible),repr(top(pool)),repr(said))
    assert next(it,None) is None
    for key in ("asks","control"):
        print(key,dict(totals[key]))


if __name__=="__main__":
    main()
