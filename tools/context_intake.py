"""Private test system intake audit. Emit counts only. Keep candidates in a private
temporary directory for review, never pass the unreviewed pool to a learner.
Read the library_stream protocol. Require a previous library_audit inventory.
"""
from collections import Counter
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import posixpath
import re
import subprocess
import sys
from urllib.parse import unquote
import zipfile

from library_audit import xml

TOPICS = {
    "spicy": {"spicy"},
    "flavor": set("taste tastes tasted flavour flavor flavours flavors spicy spiced spice spices pepper peppers seasoning seasoned salty sour bitter sweetness".split()),
    "meal": set("food meal meals soup dinner breakfast lunch stew bread kitchen meat vegetables cheese rice fruit cake".split()),
    "process": set("cook cooks cooked cooking boil boiled boiling bake baking baked fry fried simmer roast roasted prepare prepared".split()),
    "time": set("hours hour minute minutes duration".split()),
}


def paragraphs(raw):
    with zipfile.ZipFile(BytesIO(raw)) as source:
        path = xml(source,"META-INF/container.xml").find(".//{*}rootfile").attrib["full-path"]
        opf = xml(source,path)
        parts = {m.get("id"):m.get("href") for m in opf.findall("{*}manifest/{*}item")}
        for chapter, ref in enumerate(opf.findall("{*}spine/{*}itemref")):
            if ref.get("linear")=="no":
                continue
            sub = posixpath.normpath(posixpath.join(posixpath.dirname(path),unquote(parts[ref.get("idref")])))
            body = xml(source,sub).find("{*}body")
            ps = list(body.iterfind(".//{*}p"))
            for number,p in enumerate(ps):
                s=" ".join("".join(p.itertext()).split())
                yield chapter,number,s,not len(p) and 1<number<len(ps)-2


def run(stream, inventory, folder, auditor):
    eligible={r["file_hash"]:r["prose_hash"] for r in map(json.loads,inventory.read_text().splitlines())
              if r.get("status")=="screened_only"}
    folder.mkdir(mode=0o700,exist_ok=False)
    seen=set()
    texts=set()
    summary=Counter()
    sizes=Counter()
    n=0
    with (folder/"candidates.jsonl").open("x") as out:
        while True:
            header=json.loads(stream.readline())
            if "end" in header:
                assert n==header["end"]
                break
            n+=1
            if "held" in header:
                continue
            raw=stream.read(header["size"])
            assert len(raw)==header["size"]
            key=sha256(raw).hexdigest()
            fingerprint=eligible.get(key)
            if not fingerprint or fingerprint in seen:
                continue
            seen.add(fingerprint)
            rows=[]
            for j,k,s,plain in paragraphs(raw):
                tokens=set(re.findall("[a-z]+",s.casefold()))
                topics=[name for name,terms in TOPICS.items() if terms&tokens]
                if not topics:
                    continue
                summary.update("raw_"+t for t in topics)
                if (not plain or not re.fullmatch(r"[A-Z][A-Za-z ,.’'-]+[.]",s)
                    or not 6<=len(s.split())<=90 or s.casefold() in texts):
                    continue
                texts.add(s.casefold())
                rows.append((key,j,k,s,topics))
            if not rows:
                continue
            result=json.loads(subprocess.check_output([auditor,"--ids"],input="\n\n".join(r[3] for r in rows),text=True))
            assert result["paragraphs"]==len(rows)
            for i in result["accepted_ids"]:
                row=rows[i]
                summary.update("candidate_"+t for t in row[4])
                sizes[len(row[4])]+=1
                print(json.dumps(row),file=out)
    print(n,len(seen),summary,sizes)
    assert len(seen)==len(set(eligible.values()))


if __name__=="__main__":
    run(sys.stdin.buffer,Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3])
