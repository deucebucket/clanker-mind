"""Off-policy scoring from genuine draft pools. No writes to any mind.

One scalar for a unique, source-anchored answer. The learner receives only
a score margin and a preference bit. Never retain words or fit on evaluation.
The other side is the best existing competitor. A wrong extraction is penalized
even if the other reply is also poor. No claim of spontaneous fluency.
"""
from collections import Counter,defaultdict
import ast
import math
import os
import tempfile
import random
import subprocess
import sys
from check_role_receipts import cases


def lessons():
    for actor,v,obj in [
        ("Isla","tuned","harp"), ("Ned","built","hut"),
        ("Jill","bought","van"), ("Zoe","carved","statue"),
        ("Oscar","heated","soup"), ("Theo","kicked","ball"),
        ("Maxine","tossed","coin"), ("Lily","mended","sail"),
        ("Uma","dropped","plate"), ("Ian","caught","train"),
        ("Ivy","edited","photo"), ("Shane","returned","key"),
        ("Pat","hired","driver"), ("Kim","cooked","dinner"),
        ("Tia","trimmed","hedge"), ("Reed","climbed","tower"),
    ]:
        yield "teach",[f"{actor} {v} the {obj}."],f"Who {v} the {obj}?",actor


def difficult():
    # Adversarial minimal pairs unseen in lessons. A later denial can be
    # irregular, rhetorical or unrelated to the event being requested.
    for name,root,past,obj in [
        ("Belle","bring","brought","bread"), ("Grant","steal","stole","watch"),
        ("Lena","choose","chose","seat"), ("Liam","write","wrote","note"),
        ("Elle","break","broke","vase"), ("Dean","sell","sold","house"),
        ("Jon","buy","bought","farm"), ("Beth","hide","hid","book"),
    ]:
        s=f"{name} {past} the {obj}."
        q=f"Who {past} the {obj}?"
        yield "irregular",[s,f"{name} did not {root} the {obj}."],q,None
        yield "other_object",[s,f"{name} did not {root} the bike."],q,name
        yield "doubt",[s,"I am unsure if that was true."],q,None
        yield "not_sure",[f"Perhaps {name} {past} the {obj}."],q,None
        yield "different_day",[f"Yesterday, {s}"],f"Who {past} the {obj} today?",None
        yield "prefix",[s],f"Can you tell me who {past} the {obj}?",name


def fit(pairs):
    weight=0.
    for _ in range(64):
        weight+=sum(y-1./(1.+math.exp(-(m+weight))) for m,y in pairs)/len(pairs)
    return weight


def main():
    groups=list(lessons())+list(cases())+list(difficult())
    turns="\n\n".join("\n".join(["~ "+s for s in prior]+[q]) for _,prior,q,_ in groups)
    with tempfile.NamedTemporaryFile(mode="w") as f:
        env=os.environ.copy()
        env.pop("CLANKER_REVIEWED_FORMS", None)
        if "--school" in sys.argv:
            sys.argv.remove("--school")
            for base,past,x,y in [
                ("bring","brought","basket","lamp"),("steal","stole","painting","ring"),
                ("choose","chose","tile","rug"),("write","wrote","speech","poem"),
                ("break","broke","glass","mirror"),("sell","sold","car","boat"),
                ("buy","bought","ticket","jacket"),("hide","hid","box","parcel"),
            ]:
                for person,thing in [("Tara",x),("Aiden",y)]:
                    print(f"{person} did {base} the {thing}.\t{person} {past} the {thing}.",file=f)
            f.flush()
            env["CLANKER_REVIEWED_FORMS"]=f.name
        run=subprocess.run(sys.argv[1:]+["roles","trace"],input=turns+"\n",text=True,
                           capture_output=True,check=True,timeout=1200,env=env)
    training=[]
    test=[]
    for (kind,_,_,answer),line in zip(groups,run.stdout.splitlines(),strict=True):
        witnesses,drafts=map(ast.literal_eval,line.split("\t"))
        actor=witnesses[0][0] if len(witnesses)==1 else None
        proposal=next((d for d in drafts if d[0]==actor),None)
        other=max((d[1] for d in drafts if d!=proposal),default=-math.inf)
        margin=proposal[1]-other if proposal else -math.inf
        correct=bool(answer and answer.lower()==actor)
        if kind=="teach":
            if proposal and math.isfinite(margin):
                training.append((margin,int(correct)))
        else:
            test.append((kind,margin,correct,answer is not None))
    assert len(training)>=8
    print("lessons",len(training),"positive",sum(y for _,y in training))
    for label,w in [("base",0.),("supervised",fit(training)),
                    ("inverted",fit([(m,1-y) for m,y in training])),
                    ("random",fit([(m,random.Random(518+i).randrange(2)) for i,(m,_) in enumerate(training)]))]:
        rows=defaultdict(Counter)
        for kind,margin,right,answerable in test:
            selected=margin+w>=0
            rows[kind].update(n=1,targets=int(answerable),correct=int(selected and right),
                              unsupported=int(selected and not right),offered=int(margin!=-math.inf))
        print(label,round(w,4),dict(sum(rows.values(),Counter())))
        if label=="supervised":
            for k,v in rows.items():
                print(k,dict(v))


if __name__=="__main__":
    main()
