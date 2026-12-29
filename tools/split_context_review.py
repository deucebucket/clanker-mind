"""Partition manually approved paragraph IDs by source hash. Emit no prose."""
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import sys
import re


def split(folder, approvals, out, prior, novels):
    candidates = list(map(json.loads,(folder/"candidates.jsonl").read_text().splitlines()))
    pick = [int(s) for s in approvals.read_text().replace(",", " ").split()]
    assert len(set(pick))==len(pick) and all(0<=i<len(candidates) for i in pick)
    selected = [candidates[i] for i in sorted(pick)]
    prior_hashes = {r[3] for r in json.loads(prior.read_text())}
    def normalized(text):
        return " ".join(re.findall(r"\w+", text.casefold()))
    books = sorted(novels.glob("*.txt"))
    assert len(books)==15
    old = set()
    for book in books:
        for p in book.read_text().replace("\r\n","\n").split("\n\n"):
            old.update(normalized(s) for s in re.split(r"(?<=[.!?])\s+", p))
    unique = []
    for r in selected:
        key=sha256(r[3].encode()).hexdigest()
        lines={normalized(s) for s in re.split(r"(?<=[.!?])\s+", r[3])}
        if key in prior_hashes or old.intersection(lines):
            continue
        old.update(lines)
        unique.append(r)
    print("reviewed",len(selected),"retained after exact overlap screening",len(unique))
    selected=unique
    sources = sorted({r[0] for r in selected})
    assert len(sources)>=5
    out.mkdir(mode=0o700)
    receipts=[]
    for key,chapter,paragraph,text,topics in selected:
        receipts.append([key,chapter,paragraph,sha256(text.encode()).hexdigest()])
    (out/"receipts.json").write_text(json.dumps(receipts))
    for fold in range(5):
        test=set(sources[fold::5])
        for name,arm in [("train",set(sources)-test),("held",test)]:
            rows=[r for r in selected if r[0] in arm]
            assert rows
            counts=Counter(t for r in rows for t in r[4])
            print(fold,name,len(arm),len(rows),sum(len(r[3].split()) for r in rows),dict(counts))
            (out/f"{fold}.{name}").write_text("\n\n".join(r[3] for r in rows)+"\n")


if __name__=="__main__":
    split(*map(Path,sys.argv[1:]))
