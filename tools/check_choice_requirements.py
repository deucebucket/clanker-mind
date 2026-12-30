"""Paired offline choice evidence and actual reply measurements for #140."""
import ast
import re
import subprocess
import sys
from collections import Counter,defaultdict
from pathlib import Path
from check_scope_bridge import snapshot

def cases():
    for a,b,x,y in [('sailing','hiking','wind','boots'),('painting','drawing','paint','pencils'),
                    ('pottery','knitting','clay','yarn'),('camping','cycling','shelter','wheels'),
                    ('printing','writing','ink','paper'),('skating','swimming','ice','water'),
                    ('baking','gardening','flour','soil'),('fishing','photography','bait','film')]:
        for left,right in [(a,b),(b,a)]:
            rules=f"{a.title()} requires {x}. {b.title()} requires {y}."
            ask=f"Which would you pick, {left} or {right}?"
            choice=f"I'm considering {left} or {right}. Which would you choose?"
            have=f"We have {x}. We have no {y}."
            other=f"We have {y}. We have no {x}."
            follow="Does that change your choice?"
            for kind,turns,target in [
                ("direct",[rules,have,ask],a),
                ("opposite",[rules,other,ask],b),
                ("follow",[rules,choice,have+" "+follow],a),
                ("revision",[rules,have,ask,"Actually, we have "+y+". Actually, we have no "+x+". "+follow],b),
                ("conflict",[rules,have,ask,other+" "+follow],None),
                ("unknown",[rules,f"We have no {y}.",ask],None),
                ("both",[rules,f"We have {x}. We have {y}.",ask],None),
                ("neither",[rules,f"We have no {x}. We have no {y}.",ask],None),
                ("quote",['“'+rules+'”',have,ask],None),
                ("reset",[rules,have,'',ask],None),
                ("refused",[rules,have,ask,"Do not pick for me."],None),
                ("switch",[rules,choice,"Let's talk about something else.",have+" "+follow],None),
            ]:
                yield kind,turns,(left,right),target

def transfer(holdout=False):
    rows=Path(__file__).with_name('requirement_holdout.tsv' if holdout else 'requirement_transfer.tsv').read_text().splitlines()
    assert len(rows)==len(set(rows))==(16 if holdout else 24)
    for row in rows:
        kind,a,b,target,*turns=row.split('\t')
        assert target in (a,b,'-') and len(turns)==3
        assert all(s.endswith(('?','.')) for s in turns)
        yield kind,turns,(a,b),None if target=='-' else target

def main(binary,weights,engine,*flags):
    fresh='--transfer' in flags
    holdout='--holdout' in flags
    flags=[f for f in flags if f not in ('--transfer','--holdout')]
    rows=list(transfer(holdout) if fresh or holdout else cases())
    assert len(rows)==(16 if holdout else 24 if fresh else 192)
    before=snapshot(Path(weights))
    data='\n\n'.join('\n'.join(turns) for _,turns,*_ in rows)+'\n'
    p=subprocess.run([binary,weights,engine,'roles','choices','--carry-options',*flags],
        input=data,capture_output=True,text=True,timeout=1800,check=True)
    assert before==snapshot(Path(weights))
    out=iter(p.stdout.splitlines())
    counts=defaultdict(Counter)
    for kind,turns,options,target in rows:
        for turn in turns:
            if not turn:continue
            pair,said,pool,*trace=map(ast.literal_eval,next(out).split('\t'))
            assert said==max(reversed(pool),key=lambda d:d[1],default=('',0,[]))[0]
            for _,score,parts in pool:
                assert len(parts)==14 and abs(score-sum(v for _,v in parts))<1e-7
        selection,source,proof=trace[0] if trace else ('',0,[])
        if selection:
            expected_offer = 2 if kind == 'follow' else 3
            evidence = {'follow':3,'revision':4}.get(kind,2)
            assert source == expected_offer and pair == (*options, source)
            assert list(proof) == [1,evidence,1,evidence]
        elif trace:
            assert source == 0 and not any(proof)
        names=lambda s:set(re.findall('[a-z]+',s.lower()))&set(options)
        counts[kind].update(n=1,pair=pair[:2]==options,supported=bool(target and selection==target),
            incorrect=bool(selection and selection!=target),available=any(target==d[0].lower() for d in pool),
            exact=said.lower()==target,wrong_word=said.lower() in options and said.lower()!=target,
            mentioned=bool(names(said)),pool=any(names(d[0]) for d in pool),copy=said in turns and bool(said))
        print(kind,options,target,pair,selection,source,proof,repr(said))
    assert next(out,None) is None
    for kind,c in counts.items():print('summary',kind,dict(c))
if __name__=='__main__':main(*sys.argv[1:])
