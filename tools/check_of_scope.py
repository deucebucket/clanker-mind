"""Counterexamples and fresh offers for #140. Report abstention separately."""
import ast
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from check_scope_bridge import snapshot


def trials():
    for family,pairs in [
        ('transport',[('basket','plums'),('tin','biscuits'),('flask','coffee'),('sack','potatoes')]),
        ('depiction',[('photo','dogs'),('drawing','birds'),('painting','horses'),('recording','waves')]),
        ('topic',[('history','art'),('map','France'),('list','names'),('book','poems')]),
    ]:
        for relation,word in pairs:
            for reverse in [False,True]:
                a,b=f'a {relation} of {word}','flowers'
                if reverse:
                    a,b=b,a
                offer=f'Could you bring {a} or {b}?'
                for n in [True,False]:
                    yes,no=(word,'flowers') if n else ('flowers',word)
                    yield family,[offer,f'We have {yes}. We have no {no}. What should we take instead?'],yes.lower() if family=='transport' else None


def run(binary,bank,engine):
    rows=list(trials())
    assert len(rows)==len({tuple(t) for _,t,*_ in rows})==48
    before=snapshot(Path(bank))
    p=subprocess.run([binary,bank,engine,'roles','choices','--carry-options','--requirements','--choice-gaps'],
        input='\n\n'.join('\n'.join(t) for _,t,*_ in rows)+'\n',text=True,capture_output=True,check=True,timeout=1200)
    assert before==snapshot(Path(bank))
    lines=iter(p.stdout.splitlines())
    totals=defaultdict(Counter)
    for family,turns,target in rows:
        for _ in turns:
            pair,said,pool,proof,gaps=map(ast.literal_eval,next(lines).split('\t'))
            assert said==max(reversed(pool),key=lambda d:d[1],default=('',0,[]))[0]
            for _,score,terms in pool:
                assert len(terms)==14 and abs(sum(v for _,v in terms)-score)<1e-7
        if proof[0]:
            assert proof[1:]==(1,[1,2,1,2])
        totals[family].update(n=1,pair=bool(pair[0]),supported=bool(proof[0] and proof[0]==target),
            wrong=bool(proof[0] and proof[0]!=target),exact=said.lower()==target,
            named=bool(set(re.findall('[a-z]+',said.lower())).intersection(turns[1].lower().split('.')[0].split()[2:])))
    assert next(lines,None) is None
    for family,c in totals.items():
        print('summary',family,dict(c))


if __name__=='__main__':
    run(*sys.argv[1:])
