"""Offline #140/#68. Track the object, contents, evidence and actual speech separately."""
import ast
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from check_scope_bridge import snapshot


def trials():
    for loose, vessel, contents in [
        ('pears','bottle','juice'), ('bread','jar','honey'),
        ('oranges','bag','nuts'), ('crackers','box','cereal'),
        ('bananas','carton','milk'), ('apples','can','soup'),
    ]:
        packed=f'a {vessel} of {contents}'
        for a,b in [(loose,packed),(packed,loose)]:
            offer=f"Would you take {a} or {b}?"
            heads=(a.split()[-1],b.split()[-1])
            report=f"I found a leak in the {vessel}."
            q="What should we bring instead?"
            for kind,turns,target in [
                ('observed',[report,q],None),
                ('combined',[f"{contents.capitalize()} sounds good. {report} {q}"],None),
                ('other',[f"I found a leak in the sink. {q}"],None),
                ('spare',[report,f"We have another {vessel}. {q}"],None),
                ('quoted',[f'“{report}” {q}'],None),
                ('withdraw',[report,"Forget that.",q],None),
                ('owner',[report,"What should they bring instead?"],None),
                ('unavailable',[f"We have no {contents}. We have {loose}. {q}"],loose),
                ('opposite',[f"We have no {loose}. We have {contents}. {q}"],contents),
                ('partial',[f"We have no {contents}. {q}"],None),
                ('conflict',[f"We have no {contents}. We have {loose}. We have {contents}. {q}"],None),
                ('repair',[f"We have no {contents}. We have {loose}. {q}",f"Actually, we have {contents}. Actually, we have no {loose}. {q}"],contents),
            ]:
                yield kind,[offer,*turns],heads,vessel,contents,target


def run(binary,bank,engine,*flags):
    guarded='--guarded' in flags
    rows=list(trials())
    assert len(rows)==len({tuple(t) for _,t,*_ in rows})==144
    before=snapshot(Path(bank))
    proc=subprocess.run([binary,bank,engine,'roles','choices','--carry-options','--requirements','--choice-gaps'],
        input='\n\n'.join('\n'.join(t) for _,t,*_ in rows)+'\n',text=True,capture_output=True,check=True,timeout=1800)
    assert before==snapshot(Path(bank))
    lines=iter(proc.stdout.splitlines())
    counts=defaultdict(Counter)
    for kind,turns,heads,vessel,contents,target in rows:
        for n,turn in enumerate(turns,1):
            pair,said,pool,proof,gaps=map(ast.literal_eval,next(lines).split('\t'))
            assert said==max(reversed(pool),key=lambda d:d[1],default=('',0,[]))[0]
            for _,score,terms in pool:
                assert len(terms)==14 and abs(sum(v for _,v in terms)-score)<1e-7
            if n==1:
                initial=pair==(*heads,1)
            if guarded or '--assert' in flags:
                assert initial and pair in [(*heads,1),('','',0)]
                if n==1:
                    assert not proof[0]
                if not guarded and kind=='repair' and n==2:
                    assert proof==(next(h for h in heads if h!=contents),1,[1,2,1,2])
        active=kind not in ('other','quoted','withdraw','owner')
        if guarded or '--assert' in flags:
            assert (pair==(*heads,1))==active,(kind,pair)
            if guarded:
                assert not proof[0]
                if active:
                    source=2 if kind in ('observed','combined','spare') else 1
                    assert gaps==[(contents,vessel,source)],(kind,gaps)
                else:
                    assert not gaps
            elif target:
                t=len(turns)
                assert proof==(target,1,[1,t,1,t]) and not gaps,(kind,proof,gaps)
            else:
                assert not proof[0],(kind,proof)
                if kind in ('observed','combined','spare'):
                    assert gaps==[(contents,vessel,2)],(kind,gaps)
                elif not active:
                    assert not gaps
        def mentions(s,words):
            return bool(set(re.findall('[a-z]+',s.lower())).intersection(words))
        labels=(*heads,vessel)
        counts[kind].update(n=1,initial=initial,pair=pair==(*heads,1),supported=bool(proof[0] and proof[0]==target),
            wrong=bool(proof[0] and proof[0]!=target),available=any(d[0].lower()==target for d in pool),
            exact=said.lower()==target,mentions=mentions(said,labels),pool=any(mentions(d[0],labels) for d in pool),
            asks=any('?' in d[0] and mentions(d[0],[contents,vessel]) for d in pool),
            asked='?' in said and mentions(said,[contents,vessel]),copy=said in turns)
    assert next(lines,None) is None
    for kind,c in counts.items():
        print('summary',kind,dict(c))


if __name__=='__main__':
    run(*sys.argv[1:])
