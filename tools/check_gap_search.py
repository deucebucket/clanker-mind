"""Measure whether the learned question graph reaches real choice gaps (#68)."""
import ast
import math
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from check_scope_bridge import snapshot
from check_project_choices import cases as projects
from check_packed_choices import trials as packed


def cases():
    for kind,turns,*_ in projects():
        if kind in ('partial','unsupported','contradiction','both_resources','withhold'):
            yield kind,turns
    for kind,turns,*_ in packed():
        if kind in ('observed','withdraw','combined'):
            yield kind,turns


def run(binary,bank,engine):
    rows=list(cases())
    assert len(rows)==len({tuple(t) for _,t in rows})==116
    before=snapshot(Path(bank))
    def replay(flag):
        p=subprocess.run([binary,bank,engine,'roles','choices','--carry-options','--requirements',flag],
            input='\n\n'.join('\n'.join(t) for _,t in rows)+'\n',text=True,capture_output=True,check=True,timeout=2400)
        assert before==snapshot(Path(bank))
        return iter(p.stdout.splitlines())
    control=replay('--choice-gaps')
    trial=replay('--gap-search')
    totals=defaultdict(Counter)
    def words(s):
        return set(re.findall('[a-z]+',s.lower()))
    for kind,turns in rows:
        for turn in turns:
            original=next(control)
            prefix,output=next(trial).rsplit('\t',1)
            assert prefix==original
            pair,said,pool,proof,gaps=map(ast.literal_eval,original.split('\t'))
            searches=ast.literal_eval(output)
            assert len(gaps)==len(searches)
            for (head,feature,_),(n,(score,question)) in zip(gaps,searches):
                labels={head,feature.split(':')[-1]}-{''}
                assert bool(n)==bool(question)
                if n:
                    assert math.isfinite(score) and question.endswith('?') and labels & words(question)
                    assert words(question)!=words(turn) or question.lower().split()!=turn.lower().split()
        totals[kind].update(n=1)
        if kind in ('withdraw','withhold','both_resources'):
            assert not gaps and not searches
            continue
        assert len(gaps)==1,(turns,gaps)
        totals[kind].update(gaps=1,existing=any('?' in d[0] and bool(labels & words(d[0])) for d in pool),
            winner='?' in said and bool(labels & words(said)),found=bool(n),both=len(labels)==2 and labels<=words(question),
            copied=any(question.casefold()==t.casefold() for t in turns))
        if n and totals[kind]['found']<=2:
            print('sample',kind,repr(gaps),repr(question))
    assert next(control,None) is None and next(trial,None) is None
    for kind,c in totals.items():
        print('summary',kind,dict(c))


if __name__=='__main__':
    run(*sys.argv[1:])
