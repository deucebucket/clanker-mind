"""Compare corrected, uncorrected and absent evidence on untouched pools."""
from collections import Counter,defaultdict
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from choice_feedback import Feedback,inspect_row,winner


def evaluate(model,rows):
    counts=defaultdict(Counter)
    for row in rows:
        if row["learn"]:
            continue
        inspect_row(row)
        j=winner(row,model)
        old=winner(row)
        d=row["drafts"][j]
        previous=row["drafts"][old]
        if not row["active"]:
            assert j==old
        changed=j!=old
        c=counts[row["group"]]
        c.update(rows=1,changed=changed,copied=d["copy"],
                 single_pool=any(x["kind"]=="single" for x in row["drafts"]),
                 single_gained=d["kind"]=="single" and previous["kind"]!="single",
                 single_lost=d["kind"]!="single" and previous["kind"]=="single",
                 attunement_delta=d["parts"][8]-previous["parts"][8])
        c[d["kind"]]+=1
    return counts


def main():
    source,target=map(lambda p:json.loads(Path(p).read_text()),sys.argv[1:3])
    if source["version"]==target["version"]:
        raise ValueError("expected independent banks")
    dev={r["id"]:r for r in source["rows"] if r["learn"]}
    votes=json.loads(Path(sys.argv[3]).read_text())
    model=Feedback(source["version"])
    if source["version"]!=votes["version"]:
        raise ValueError("stale review set")
    for event,stamp,preferred,other in votes["votes"]:
        row=dev[event]
        model.review(source["version"],row,preferred,other)
        assert model.events[event][0]==stamp
    with TemporaryDirectory() as tmp:
        file=Path(tmp)/"feedback.json"
        model.save(file)
        loaded=Feedback.read(file,source["version"],dev)
        assert loaded.weights()==model.weights()
    print("events",len(model.events),"weights",model.weights())
    for data in (source,target):
        rows=data["rows"]
        # Transfer the numeric weights only. A vote from the other model is
        # invalid here and can never address a decision in the target set.
        for label,m in (("untaught",None),("reviewed",loaded)):
            for group,c in evaluate(m,rows).items():
                print(label,group,dict(c))
    # Contrast sensitivity, never used to choose a different set of votes.
    for event,stamp,preferred,other in votes["votes"]:
        for mode in ("omit","reverse"):
            if mode=="omit":
                model.review(model.version,dev[event],None)
            else:
                model.review(model.version,dev[event],other,preferred)
            for bank,data in enumerate((source,target)):
                metrics=evaluate(model,data["rows"])
                summary=sum(metrics.values(),Counter())
                # Counter addition drops negative numbers. Sum signed terms directly.
                delta=sum(c["attunement_delta"] for c in metrics.values())
                print(mode,event,bank,
                      *(summary[k] for k in ("changed","single","self","question","copied")),round(delta,6))
            model.review(model.version,dev[event],preferred,other)
            assert model.events==loaded.events
    for event in list(model.events):
        model.review(source["version"],dev[event],None)
    assert model.weights()==[0.]*8
    assert all(evaluate(model,x["rows"])==evaluate(None,x["rows"]) for x in (source,target))


if __name__=="__main__":
    main()
