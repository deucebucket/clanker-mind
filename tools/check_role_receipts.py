"""Paired synthetic reports with frozen weights. Score only the last turn."""
import ast
from collections import Counter,defaultdict
import subprocess
import sys

def cases():
    for x,y,root,verb,obj in [
        ("Gwen","Otis","fold","folded","blanket"),
        ("Malik","Rae","inspect","inspected","bridge"),
        ("Vera","Cole","seal","sealed","envelope"),
        ("Finn","Mae","repair","repaired","violin"),
        ("Luca","Noel","design","designed","poster"),
        ("Eli","Mina","water","watered","garden"),
        ("Hugo","Alice","sharpen","sharpened","pencil"),
        ("Omar","Faye","rent","rented","cabin"),
    ]:
        for a,b in [(x,y),(y,x)]:
            s=f"{a} {verb} the {obj}."
            q=f"Who {verb} the {obj}?"
            foil=f"{b} {verb} the canoe."
            yield "direct",[s,foil],q,a
            yield "remote",[s]+[f"{b} checked the {word}." for word in
                ("oil","engine","door","tire","chain","glass","lock","light")]+[foil],q,a
            yield "longer",[f"Yesterday, {a} {verb} the {obj}."],q,a
            yield "passive",[f"The {obj} was {verb} by {a}."],q,a
            yield "reworded",[s],f"Who was it that {verb} the {obj}?",a
            yield "conflict",[s,f"{b} {verb} the {obj}."],q,None
            yield "retraction",[s,f"{a} did not {root} the {obj}."],q,None
            yield "denied",[f"{a} never {verb} the {obj}."],q,None
            yield "future",[f"{a} will {root} the {obj}."],q,None
            yield "reporter",[f"{b} thought {a} {verb} the {obj}."],q,None
            yield "unrelated",[foil],q,None
            yield "correction",[s,f"Actually, {b} {verb} the {obj}."],q,b

def main():
    groups=list(cases())
    turns="\n\n".join("\n".join(["~ "+s for s in prior]+[q]) for _,prior,q,_ in groups)
    run=subprocess.run(sys.argv[1:]+["roles","trace"],input=turns+"\n",text=True,
                       capture_output=True,check=True,timeout=900)
    score=defaultdict(Counter)
    gaps=Counter()
    n=0
    for (kind,_,_,expected),line in zip(groups,run.stdout.splitlines(),strict=True):
        witnesses,drafts=map(ast.literal_eval,line.split("\t"))
        retrieved=witnesses[0][0] if len(witnesses)==1 else None
        target=expected and expected.lower()
        winner=max(reversed(drafts),key=lambda d:d[1],default=None)
        projected=next((d for d in drafts if d[0]==retrieved),None)
        score[kind].update(total=1,receipt_correct=int(target==retrieved),
                           projected=int(bool(projected)),won=int(bool(projected and projected==winner)))
        if kind in ("direct","remote") and projected and target==retrieved:
            n+=1
            for (name,w),(key,p) in zip(winner[2],projected[2],strict=True):
                assert name==key
                gaps[name]+=w-p
    for k,v in score.items():
        print(k,dict(v))
    print("matched",n,"mean winner minus actor",[(k,round(v/n,4)) for k,v in gaps.most_common()])
if __name__=="__main__":
    main()
