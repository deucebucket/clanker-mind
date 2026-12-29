"""Project actual frozen drafts into anonymous measurements for #145."""
import ast
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from check_choice_grounding import cases, classify
from check_choice_agreement import mentions
from check_report_paths import snapshot

# Reserve complete topics, both orders and all phrasings, before inspection.
LESSONS = {2, 4, 5, 9, 13, 20}
TERMS = "answers holds steers fit taught called worn recites attuned keeps agrees repeats length more".split()


def signature(text, pair):
    tokens=re.findall("[a-z]+",text.lower())
    names=mentions(text,pair)
    return [
        int(len(names)==1),int(len(names)>1),int("?" in text),
        int(any(t in {"i","me","my","mine","myself"} for t in tokens)),
        int(any(t in {"you","your","yours","yourself"} for t in tokens)),
        int(any(t in {"also","too","again","always","never"} for t in tokens)),
        int(len(re.findall(r"[.!?]+",text))>1),
        int(any(t in {"no","neither","not","nor"} for t in tokens)),
    ]


def project(d,pair,h):
    text,worth,parts=d
    assert [key for key,_ in parts]==TERMS
    assert abs(sum(v for _,v in parts)-worth)<1e-8
    return dict(score=worth,parts=[v for _,v in parts],features=signature(text,pair),
                kind=classify(text,pair),copy=text in h)


def main():
    bank=Path(sys.argv[2])
    snap=snapshot(bank)
    env=dict(os.environ,CLANKER_FOCUS_OPTIONS="1")
    env.pop("CLANKER_TRACE_OPTIONS",None)
    selected=[(i,g,p,h) for i,(g,p,h) in enumerate(cases())
              if g in ("prior","new","direct") or (i-144)//5<4]
    payload="\n\n".join("\n".join(h) for _,_,_,h in selected)+"\n"
    run=subprocess.run(sys.argv[1:4]+["roles","choices","--carry-options"],
                       input=payload,capture_output=True,check=True,text=True,env=env,timeout=2400)
    assert snap==snapshot(bank)
    lines=iter(run.stdout.splitlines())
    rows=[]
    for i,g,p,h in selected:
        for _ in h:
            event,said,pool=map(ast.literal_eval,next(lines).split("\t"))
        assert event==((*p,1) if g in ("prior","direct","new") else ("","",0))
        drafts=[project(d,p,h) for d in pool]
        assert drafts and said==max(reversed(pool),key=lambda d:d[1])[0]
        learn=g=="prior" and i//6 in LESSONS
        if learn and i%6==0 and "--inspect" in sys.argv:
            # View only development outputs. Neither text nor option IDs
            # enter the numeric export or subsequent learned state.
            winner=max(reversed(range(len(pool))),key=lambda j:pool[j][1])
            print(i,p,"original",winner,repr(said))
            for j,d in enumerate(pool):
                if j!=winner and mentions(d[0],p):
                    print(i,j,repr(d[0]))
        rows.append(dict(id=i,group=g,learn=learn,active=bool(event[2]),drafts=drafts))
    assert next(lines,None) is None and len(rows)==220
    version=hashlib.sha256(Path(sys.argv[1]).read_bytes()+str(snap).encode()
                          +Path(__file__).read_bytes()+payload.encode()).hexdigest()
    out=Path(sys.argv[4])
    with out.open("x") as f:
        json.dump(dict(version=version,rows=rows),f,allow_nan=False)
    print("projected",len(rows),"conversations",sum(len(r["drafts"]) for r in rows),"drafts")


if __name__=="__main__":
    main()
