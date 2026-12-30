"""Compare final noun reference with pre-change frozen paths on both banks."""
import ast
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from check_packed_choices import trials
from check_scope_bridge import snapshot


def histories():
    for kind,turns,_,vessel,*_ in trials():
        if kind in ('observed','combined','spare','withdraw','quoted','other','owner'):
            yield kind,turns,vessel
    for vessel,contents in [('flask','tea'),('basket','plums'),('pitcher','lemonade'),('drum','oil')]:
        for a,b in [('candy',f'a {vessel} of {contents}'),(f'a {vessel} of {contents}','candy')]:
            offer=f'Could you bring {a} or {b}?'
            observation=f'The {vessel} has a dent.'
            yield 'fresh',[offer,observation,'Which should we take instead?'],vessel
            yield 'closed',[offer,observation,'Forget that.','Which should we take instead?'],vessel


def run(binary,bank,engine,prior):
    rows=list(histories())
    assert len(rows)==len({tuple(t) for _,t,_ in rows})==100
    before=snapshot(Path(bank))
    def replay(exe):
        r=subprocess.run([exe,bank,engine,'roles','choices','--carry-options','--requirements','--nominal-search'],
            input='\n\n'.join('\n'.join(t) for _,t,_ in rows)+'\n',text=True,capture_output=True,timeout=1800,check=True)
        assert before==snapshot(Path(bank))
        return iter(r.stdout.splitlines())
    old=replay(prior)
    new=replay(binary)
    totals=defaultdict(Counter)
    for kind,turns,vessel in rows:
        for turn in turns:
            a,former=next(old).rsplit('\t',1)
            b,current=next(new).rsplit('\t',1)
            assert a==b
            original=ast.literal_eval(former)
            search=ast.literal_eval(current)
            assert len(original)==len(search)
            for target,stock,paths in search:
                assert target==vessel and stock==0
                for support,score,q in paths:
                    assert support>=2 and score<=0 and q.endswith(f' the {vessel}?') and ',' not in q
        c=totals[kind]
        c.update(n=1)
        if kind in ('withdraw','quoted','other','owner','closed'):
            assert not search
            continue
        assert len(search)==1
        old_paths=original[0][-1]
        new_paths=search[0][-1]
        c.update(old=bool(old_paths),qualified=bool(old_paths and old_paths[0][2].endswith(f' the {vessel}?')),
                 changed=bool(new_paths),copy=bool(new_paths and new_paths[0][2] in turns))
        if vessel=='can' or c['n']==1:
            print(kind,vessel,old_paths[:1],new_paths[:1])
    assert next(old,None) is None and next(new,None) is None
    for k,c in totals.items():
        print('summary',k,dict(c))


if __name__=='__main__':
    run(*sys.argv[1:])
