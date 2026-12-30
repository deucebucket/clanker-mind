"""#68 / #140. Replay a missing relation with and without speaker evidence."""
import ast
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from check_scope_bridge import snapshot


def cases():
    for loose,container,contents in [
        ('cookies','pitcher','lemonade'),('beans','barrel','rice'),
        ('towels','case','tools'),('plates','basket','grapes'),
    ]:
        for rev in [False,True]:
            a,b=loose,f'a {container} of {contents}'
            if rev:
                a,b=b,a
            intro=f"Would you bring {a} or {b}?"
            ask="What should we pack instead?"
            supply=f"We have {contents}. We have no {loose}. {ask}"
            teach=f"We use the {container} to carry {contents}."
            update=f"Actually, we have {loose}. Actually, we have no {contents}. {ask}"
            problem=f"The {container} has a hole. {ask}"
            for kind,steps,target in [
                ('unresolved',[supply],None),
                ('explained',[supply,teach+' '+ask],contents),
                ('reversed',[supply,teach+' '+ask,update],loose),
                ('damaged',[supply,teach,problem],None),
                ('cleared',[supply,teach,problem,f"We can still use the {container}. {ask}"],contents),
                ('unrelated',[supply,teach.replace(container,'wagon')+' '+ask],None),
                ('wrong_contents',[supply,teach.replace(contents,'chalk')+' '+ask],None),
                ('quotation',[supply,f'“{teach}” {ask}'],None),
                ('withdrawn',[supply,teach,'Forget that.',ask],None),
                ('other_owner',[supply,teach.replace('We','They')+' '+ask],None),
            ]:
                yield kind,[intro,*steps],(a.split()[-1],b.split()[-1]),container,contents,target


def run(binary,bank,engine):
    rows=list(cases())
    assert len(rows)==len({tuple(t) for _,t,*_ in rows})==80
    before=snapshot(Path(bank))
    p=subprocess.run([binary,bank,engine,'roles','choices','--carry-options','--requirements','--choice-gaps'],
        input='\n\n'.join('\n'.join(t) for _,t,*_ in rows)+'\n',text=True,capture_output=True,check=True,timeout=1200)
    assert before==snapshot(Path(bank))
    lines=iter(p.stdout.splitlines())
    totals=defaultdict(Counter)
    for kind,turns,heads,vessel,contents,target in rows:
        for n,turn in enumerate(turns,1):
            pair,said,pool,proof,gaps=map(ast.literal_eval,next(lines).split('\t'))
            assert said==max(reversed(pool),key=lambda d:d[1],default=('',0,[]))[0]
            for _,score,terms in pool:
                assert len(terms)==14 and abs(sum(v for _,v in terms)-score)<1e-7
            if n<=2:
                assert pair==(*heads,1) and not proof[0] and gaps==[(contents,vessel,1)],(kind,turn,pair,proof,gaps)
            if n==4 and kind in ('damaged','cleared'):
                assert not proof[0] and gaps==[(contents,vessel,4)]
        if target:
            stock=4 if kind=='reversed' else 2
            evidence=[v for h in heads for v in (3 if h==contents else 1,stock)]
            assert pair==(*heads,1) and proof==(target,1,evidence) and not gaps,(kind,pair,proof,gaps)
        else:
            assert not proof[0]
            if kind not in ('damaged','unresolved'):
                assert not gaps and not pair[0],(kind,pair,gaps)
        totals[kind].update(n=1,supported=bool(proof[0]),exact=said.lower()==target,
            available=any(d[0].lower()==target for d in pool),copy=said in turns,
            names_option=said.lower() in heads)
    assert next(lines,None) is None
    for family,c in totals.items():
        print('summary',family,dict(c))


if __name__=='__main__':
    run(*sys.argv[1:])
