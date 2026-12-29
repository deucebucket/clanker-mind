"""Test candidate words on disjoint dialogues. No target enters the evaluation pipe."""
from collections import Counter
from pathlib import Path
import subprocess
import sys
import shutil
import tempfile
from check_questions import cases, variants, EXPECTED, words, digest, prevalidate

ROOT = Path(__file__).resolve().parents[1]


def rank(line):
    return [(w,float(x)) for pair in line.split() for w,x in [pair.rsplit(":",1)]]


def measure(child):
    def send(*fields):
        assert all("\t" not in f and "\n" not in f for f in fields)
        print(*fields,sep="\t",file=child.stdin,flush=True)

    # The small discovery set supplies word labels, never scripted answers.
    base=cases()
    for group,labels in zip(base,EXPECTED):
        send("new")
        for j,t in enumerate(group):
            if j in labels:
                send("teach",t["text"],labels[j])
            send("turn",t["text"])
    send("freeze")
    results=[Counter(),Counter()]
    by_kind=[Counter(),Counter()]
    matched=[[],[]]
    groups,answers=map(list,zip(*variants()))
    prevalidate(groups,answers,"transfer",matched=True)
    for group,labels in zip(groups,answers):
        send("new")
        for j,t in enumerate(group):
            send("ask",t["text"])
            response=child.stdout.readline().rstrip("\n").split("\t")
            assert len(response)==2,response
            send("turn",t["text"])
            for method,field in enumerate(response):
                candidates=rank(field)
                metrics=results[method]
                if j not in labels:
                    metrics["other_turns"]+=1
                    metrics["unrequested_proposals"]+=bool(candidates)
                    continue
                targets=words(labels[j])
                assert not targets.intersection(words(t["text"]))
                metrics["requests"]+=1
                metrics["all_present"]+=targets.issubset(w for w,_ in candidates)
                highest={w for w,s in candidates if s==candidates[0][1]}
                metrics["no_candidate"]+=not candidates
                metrics["top_tie"]+=len(highest)>1
                single=len(targets)==1
                metrics["single_target"]+=single
                right=targets==highest and single
                metrics["single_correct"]+=right
                metrics["single_wrong"]+=single and len(highest)==1 and not right
                metrics["multiple_targets"]+=not single
                metrics["multi_top_set"]+=not single and targets==highest
                if single:
                    by_kind[method][t["kind"]+"_attempts"]+=1
                    by_kind[method][t["kind"]+"_hits"]+=right
                matched[method].append((targets,highest))
    for name,metrics,kinds,rows in zip(["links","learned roles"],results,by_kind,matched):
        assert metrics["requests"]==48 and metrics["other_turns"]==96
        pairs=[(rows[i+j],rows[i+j+2]) for i in range(0,len(rows),4) for j in range(2)]
        swapped=[(a,b) for a,b in pairs if a[0]!=b[0]]
        print(name,dict(metrics))
        print("different targets in both variants",sum(a[0]==a[1] and b[0]==b[1] for a,b in swapped),"/",len(swapped))
        print(dict(sorted(kinds.items())))


def main(source):
    before=digest(source)
    with tempfile.TemporaryDirectory() as temp:
        store=Path(temp)/"trial.words"
        shutil.copyfile(source,store)
        with subprocess.Popen([ROOT/"target/release/examples/bindings",store],text=True,
                              stdin=subprocess.PIPE,stdout=subprocess.PIPE) as child:
            try:
                measure(child)
            finally:
                child.stdin.close()
            assert child.wait(timeout=30)==0
        assert digest(store)==before and list(Path(temp).iterdir())==[store]
    assert digest(source)==before


if __name__=="__main__":
    main(Path(sys.argv[1]))
