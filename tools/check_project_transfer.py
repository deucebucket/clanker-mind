"""Previously unseen forms for the frozen project reader. Keep misses visible."""
import ast
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from check_scope_bridge import snapshot


def rows():
    for a,b,x,y in [
        ("carve stamps","stitch patches","rubber","thread"),
        ("press flowers","cast tiles","books","plaster"),
        ("dye shirts","weave baskets","dye","reeds"),
    ]:
        left,right=a.split()[-1],b.split()[-1]
        offer=f"We can {a} or {b}."
        rules=f"To {a} we need {x}. To {b} we need {y}."
        stock=f"We have {y}. We have no {x}."
        ask="Which activity could you choose?"
        for kind,turns,target in [
            ("vocabulary",[offer,rules,stock,ask],right),
            ("offer",[f"Should we {a} or {b}?",rules,stock,ask],right),
            ("needs",[offer,f"We need {x} to {a}. We need {y} to {b}.",stock,ask],right),
            ("stock",[offer,rules,f"We've got {y}. We're out of {x}.",ask],right),
            ("switch",[offer,rules,stock,ask,f"Actually, we have {x}. Actually, we have no {y}. Would this change your pick?"],left),
            ("another_owner",[offer,rules,f"I have {y}. We have no {x}.",ask],None),
            ("uncertain",[offer,rules,f"We may have {y}. We have no {x}.",ask],None),
            ("new_topic",[offer,rules,stock,"We need to talk about lunch.",ask],None),
        ]:
            yield kind,turns,(left,right),target


def run(binary,bank,engine,cases=rows):
    trials=list(cases())
    assert len(trials)==len({tuple(t) for _,t,*_ in trials})==24
    data='\n\n'.join('\n'.join(turns) for _,turns,*_ in trials)+'\n'
    before=snapshot(Path(bank))
    p=subprocess.run([binary,bank,engine,'roles','choices','--carry-options','--requirements','--choice-gaps'],
                     input=data,text=True,capture_output=True,timeout=1200,check=True)
    assert before==snapshot(Path(bank))
    lines=iter(p.stdout.splitlines())
    counts=defaultdict(Counter)
    for kind,turns,heads,target in trials:
        for turn in turns:
            pair,said,pool,proof,gaps=map(ast.literal_eval,next(lines).split('\t'))
            assert said==max(reversed(pool),key=lambda d:d[1],default=('',0,[]))[0]
            for _,score,parts in pool:
                assert len(parts)==14 and abs(sum(v for _,v in parts)-score)<1e-7
        selected,source,events=proof
        if selected:
            t=5 if kind=='switch' else 3
            expected=[2,t,2,t]
            if cases is not rows:
                first,second=turns[1].split()[2:5:2]
                a,b=(t,3) if first < second else (3,t)
                expected=[2,a,2,b,2,t]
            assert pair==(*heads,1) and source==1 and events==expected and not gaps
        words=set(re.findall('[a-z]+',said.lower()))
        counts[kind].update(n=1,pair=pair==(*heads,1),supported=bool(selected and selected==target),
            wrong=bool(selected and selected!=target),available=any(d[0].lower()==target for d in pool),
            exact=said.lower()==target,mentions=bool(words.intersection(heads)),copy=said in turns)
        print(kind,heads,target,pair,proof,repr(said))
    assert next(lines,None) is None
    for kind,c in counts.items():
        print('summary',kind,dict(c))


if __name__=='__main__':
    run(*sys.argv[1:])
