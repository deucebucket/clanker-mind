"""Read-only comparison of ordinary drafts, literal paths and nominal transfer."""
import ast
import math
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from check_gap_search import cases
from check_scope_bridge import snapshot


def extra():
    # Ambiguous familiar words are deliberately used as objects here.
    for product,feature in [
        ('mirrors','glass'), ('signs','paint'), ('figures','clay'), ('baskets','willow'),
        ('necklaces','amber'), ('cakes','honey'), ('blankets','rose wool'), ('posters','blue ink'),
    ]:
        a=f"make {product}"
        for x,y in [(a,'print labels'),('print labels',a)]:
            intro=f"We can {x} or {y}."
            needs=f"We need {feature} to {a}. To print labels we need paper."
            q="Which activity could you pick?"
            for kind,last in [
                ('fresh','We have no paper. '+q),
                ('resolved',f"We have no paper. We have {feature}. "+q),
                ('different',f"We have no paper. They have {feature}. "+q),
                ('retracted',f"We have no paper. Forget that. "+q),
            ]:
                yield kind,[intro,needs,last]


def run(binary,bank,engine,*flags):
    fresh='--fresh' in flags
    rows=list(extra() if fresh else cases())
    assert len(rows)==len({tuple(t) for _,t in rows})==(64 if fresh else 116)
    before=snapshot(Path(bank))
    def replay(option):
        result=subprocess.run([binary,bank,engine,'roles','choices','--carry-options','--requirements',option],
            input='\n\n'.join('\n'.join(t) for _,t in rows)+'\n',text=True,capture_output=True,check=True,timeout=2400)
        assert before==snapshot(Path(bank))
        return iter(result.stdout.splitlines())
    old=replay('--gap-search')
    new=replay('--nominal-search')
    totals=defaultdict(Counter)
    forms=defaultdict(Counter)
    for kind,turns in rows:
        for t in turns:
            base,literal=next(old).rsplit('\t',1)
            actual,transfer=next(new).rsplit('\t',1)
            assert base==actual
            pair,said,pool,proof,gaps=map(ast.literal_eval,base.split('\t'))
            first,second=map(ast.literal_eval,[literal,transfer])
            assert len(first)==len(gaps)==len(second)
            for (head,feature,_),(target,stock,paths) in zip(gaps,second):
                assert target==(feature or head)
                questions=set()
                for witnesses,score,question in paths:
                    assert witnesses>=2 and math.isfinite(score) and score<=0
                    assert question.endswith('?') and ',' not in question and question not in questions
                    assert question.lower().endswith(' '+target.replace(':',' ')+'?')
                    assert question.lower() not in t.lower()
                    assert stock or question.split()[0].lower() not in ('do','does','can','would','could')
                    questions.add(question)
        c=totals[kind]
        c.update(n=1)
        if kind in ('withdraw','withhold','both_resources','resolved','different','retracted'):
            assert not gaps and not second,(kind,turns,gaps)
            continue
        assert len(gaps)==1,(kind,turns,gaps)
        assert stock==(kind in ('partial','contradiction','fresh'))
        target_text=target.replace(':',' ')
        if kind=='fresh':
            assert target_text==turns[1].split('need ')[1].split(' to ')[0]
        raw=first[0][1][1]
        q=paths[0][2] if paths else ''
        c.update(literal=bool(raw),literal_target=bool(raw and re.search(r'\b'+target_text+r'\b',raw.lower())),
            transfer=bool(q),copy=any(q.casefold()==t.casefold() for t in turns),
            address=bool(raw and ', ' in raw),distinct=len(paths))
        if q:
            forms[kind][q[:-len(target_text)-1].rstrip()]+=1
        if c['n']<=2:
            print('example',kind,target,repr(raw),repr(q))
    assert next(old,None) is None and next(new,None) is None
    for kind,c in totals.items():
        print('summary',kind,dict(c),dict(forms[kind]))


if __name__=='__main__':
    run(*sys.argv[1:])
