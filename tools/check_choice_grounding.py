"""Frozen speech audit. A single offered word is a narrow decision proxy only."""
import ast
from collections import Counter
import os
from pathlib import Path
import re
import subprocess
import sys

from check_choice_agreement import probes, mentions
from check_report_paths import snapshot


def cases():
    for pair,rev,opening,direct,h,q in probes():
        if not direct:
            yield "prior", pair[::-1] if rev else pair, [h,q]
    for a,b in (("oak","pine"),("lemon","lime"),("lake","river"),("bread","soup"),
                ("copper","silver"),("shirts","jackets"),("comedy","drama"),("trumpet","flute"),
                ("sun","moon"),("buses","boats"),("art","music"),("coffee","cocoa"),
                ("dancing","singing"),("autumn","spring"),("sand","snow"),("gold","green")):
        for x,y in ((a,b),(b,a)):
            offer=f"I'm deciding between {x} and {y}."
            for group,h in [
                ("new",[offer,"Which one would you pick?"]),
                ("direct",[f"Would you prefer {x} or {y}?"]),
                ("shift",[offer,"My bus was delayed this morning.","Which one would you pick?"]),
                ("other",[offer,"Nora, which one would you pick?"]),
                ("withdrawn",[offer,"Forget that.","Which of the two would you choose?"]),
            ]:
                yield group,(x,y),h


def classify(text,pair):
    tokens=re.findall("[a-z]+",text.lower())
    if not mentions(text,pair):
        return "unnamed"
    if len(tokens)==1 and text.rstrip().endswith((".","!")):
        return "single"
    if "?" in text:
        return "question"
    if len(mentions(text,pair))==2:
        return "both"
    if "i" in tokens or "my" in tokens:
        return "self"
    return "other"


def main():
    bank=Path(sys.argv[2])
    before=snapshot(bank)
    rows=list(cases())
    assert len(rows)==304
    env=dict(os.environ)
    env.pop("CLANKER_TRACE_OPTIONS",None)
    env.pop("CLANKER_FOCUS_OPTIONS",None)
    if "--focus" in sys.argv:
        env["CLANKER_FOCUS_OPTIONS"]="1"
    data="\n\n".join("\n".join(h) for _,_,h in rows)+"\n"
    proc=subprocess.run(sys.argv[1:4]+["roles","choices","--carry-options"],input=data,
        text=True,capture_output=True,check=True,env=env,timeout=3000)
    assert before==snapshot(bank)
    lines=iter(proc.stdout.splitlines())
    results={}
    for i,(group,pair,h) in enumerate(rows):
        for _ in h:
            bound,said,pool=map(ast.literal_eval,next(lines).split("\t"))
            assert said==max(reversed(pool),key=lambda d:d[1],default=("",0,[]))[0]
        expected=(*pair,1) if group in ("prior","new","direct") else ("","",0)
        assert bound==expected,(group,i,bound)
        label=classify(said,pair)
        c=results.setdefault(group,Counter())
        c.update(rows=1,single_available=any(classify(d[0],pair)=="single" for d in pool),
                 copied=said in h,silent=not said)
        c[label]+=1
        print(i,group,pair,label,repr(said))
    assert next(lines,None) is None
    for group,c in results.items():
        print(group,dict(c))


if __name__=="__main__":
    main()
