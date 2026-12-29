"""Offline contrastive learning over synthetic test encounters only, #145.

One decision is one observation. The state contains only signed structural
differences and numeric provenance. Neither the choice word nor the text is
available to the scoring function. No access to the live ratings archive.
"""
import hashlib
import json
import math
from pathlib import Path
import re

from choice_review_data import TERMS

WIDTH=8
SCHEMA=1


def digest(obj):
    return hashlib.sha256(json.dumps(obj,sort_keys=True,allow_nan=False).encode()).hexdigest()


def check_features(f):
    if len(f)!=WIDTH or any(type(x)!=int or x not in (0,1) for x in f):
        raise ValueError("invalid features")


def winner(row,model=None):
    def score(j):
        d=row["drafts"][j]
        return d["score"]+(model.bonus(row["active"],d["features"]) if model else 0.)
    return max(reversed(range(len(row["drafts"]))),key=score)


def inspect_row(row):
    if type(row["id"])!=int or row["id"]<0 or type(row["active"])!=bool:
        raise ValueError("invalid event")
    if not row["drafts"]:
        raise ValueError("no candidates")
    for d in row["drafts"]:
        check_features(d["features"])
        if (len(d["parts"])!=len(TERMS) or not math.isfinite(d["score"]) or
                not all(map(math.isfinite,d["parts"])) or
                abs(sum(d["parts"])-d["score"])>=1e-8):
            raise ValueError("inconsistent draft score")


class Feedback:
    def __init__(self,version):
        if not re.fullmatch("[a-f0-9]{64}",version):
            raise ValueError("invalid build")
        self.version=version
        self.events={}

    def review(self,version,row,preferred,other=None):
        if version!=self.version:
            raise ValueError("stale build")
        inspect_row(row)
        if row["learn"] is not True or row["active"] is not True:
            raise ValueError("outside reviewed development set")
        event=row["id"]
        candidates=row["drafts"]
        stamp=digest(row)
        if event in self.events and self.events[event][0]!=stamp:
            raise ValueError("changed decision")
        if preferred is None:
            if other is not None:
                raise ValueError("a removal cannot include a comparison")
            # Revoke credit without allowing this ID to take on another pool.
            self.events[event]=(stamp,None,None,[0]*WIDTH)
            return
        if type(preferred)!=int or not 0<=preferred<len(candidates):
            raise ValueError("invalid index")
        if other is None:
            other=winner(row)
        elif type(other)!=int or not 0<=other<len(candidates):
            raise ValueError("invalid comparison")
        selected=candidates[preferred]["features"]
        comparison=candidates[other]["features"]
        self.events[event]=(stamp,preferred,other,[a-b for a,b in zip(selected,comparison)])

    def weights(self):
        # Each event contributes at most unit Euclidean norm. Two neutral
        # prior observations shrink the first lessons toward zero.
        totals=[0.]*WIDTH
        observations=0
        for key in sorted(self.events):
            _,_,_,delta=self.events[key]
            norm=math.hypot(*delta)
            if not norm:
                continue
            observations+=1
            for j,x in enumerate(delta):
                totals[j]+=x/norm
        return [x/(2+observations) for x in totals]

    def bonus(self,active,features):
        check_features(features)
        if active is not True:
            return 0.
        # Bound the displacement independently of phrase length.
        return math.tanh(sum(x*w for x,w in zip(features,self.weights())))

    def save(self,path):
        path=Path(path)
        payload=dict(schema=SCHEMA,version=self.version,events=self.events)
        temp=path.with_suffix(".pending")
        with temp.open("x") as f:
            json.dump(payload,f,allow_nan=False)
        temp.replace(path)

    @classmethod
    def read(cls,path,version,development):
        obj=json.loads(Path(path).read_text())
        if obj["schema"]!=SCHEMA or obj["version"]!=version:
            raise ValueError("incompatible feedback")
        loaded=cls(version)
        for sid,(stamp,choice,other,delta) in obj["events"].items():
            idx=int(sid)
            if str(idx)!=sid or idx not in development:
                raise ValueError("unknown event")
            loaded.review(version,development[idx],choice,other)
            if loaded.events[idx]!=(stamp,choice,other,delta):
                raise ValueError("invalid provenance")
        return loaded
