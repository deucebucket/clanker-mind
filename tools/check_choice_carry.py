"""Paired frozen conversations. An option in a draft is only a mention."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_choice_agreement import probes, mentions
from check_choice_scope import generated
from check_report_paths import snapshot


def run(rows, flags):
    script = "\n\n".join("\n".join(h) for _,h,_,_ in rows)
    lines = iter(subprocess.run(sys.argv[1:4]+["roles","choices"]+flags,
        input=script+"\n", text=True, capture_output=True, check=True,
        timeout=2400).stdout.splitlines())
    for _, history, pair, source in rows:
        record = []
        for _ in history:
            event, said, pool = map(ast.literal_eval, next(lines).split("\t"))
            assert said == max(reversed(pool),key=lambda d:d[1],default=("",0,[]))[0]
            for _, score, terms in pool:
                assert len(terms)==14 and abs(sum(v for _,v in terms)-score)<1e-8
            record.append((event,said,pool))
        assert event == (*(pair or ("","")),source), (history,event)
        yield record
    assert next(lines,None) is None


def main():
    bank=Path(sys.argv[2])
    before=snapshot(bank)
    rows=[(op,[h,q],pair[::-1] if rev else pair,1)
          for pair,rev,op,direct,h,q in probes() if not direct]
    seen=set()
    for label,h,pair,src in generated():
        if src!=1 and label not in seen:
            rows.append((label,h,pair,src))
            seen.add(label)
    base=list(run(rows,[]))
    assert before==snapshot(bank)
    counts=[Counter(),Counter()]
    changed=0
    for (op,h,pair,src),a,b in zip(rows,base,run(rows,["--carry-options"]),strict=True):
        assert a[:-1]==b[:-1]
        if op=="switch":
            # This is another real carry. The most recent pair must replace
            # the first one, so the new pool need not match the baseline.
            assert b[-1][0]==(*pair,2)
            print("replacement",pair,repr(a[-1][1]),repr(b[-1][1]))
            continue
        if src!=1:
            assert a==b, op
            continue
        changed+=a[-1][1]!=b[-1][1]
        for counter,(_,said,pool) in zip(counts,(a[-1],b[-1])):
            named=mentions(said,pair)
            counter.update(rows=1,drafts=len(pool),reachable=any(mentions(d[0],pair) for d in pool),
                           winner=bool(named),single=len(named)==1,copied=said in h,silent=not said)
        print(op,pair,repr(a[-1][1]),repr(b[-1][1]))
    assert before==snapshot(bank)
    print("controls",len(seen)-1,"changed",changed,"baseline",dict(counts[0]),"carry",dict(counts[1]))


if __name__=="__main__":
    main()
