"""Locate missing topic words between an earlier report and a generated answer."""
import ast
from collections import Counter, defaultdict
import os
from pathlib import Path
import re
import subprocess
import sys

from check_scope_bridge import snapshot


def histories():
    values = 'coffee rain gardening chess music dogs travel painting bread history stars trains'.split()
    for i, value in enumerate(values):
        other = values[(i+5) % len(values)]
        for kind, report, bridge, question in [
            ('direct',f"Hey, I'm looking at a conversation about {value}. How are you?",
             "No worries, I was just asking how you're doing.",'What was the conversation I mentioned about?'),
            ('parallel',f"I read a book about {value}.", f"I also saw a film about {other}.",
             "What was the book about?"),
            ('reverse',f"I read a book about {other}.", f"I also saw a film about {value}.",
             "What was the film about?"),
            ('switch',f"I read a book about {value}.", f"I also saw a film about {other}.",
             "How are you feeling today?"),
            ('uncertain',f"If I read a book about {value}, I might enjoy it.",
             "I haven't picked one yet.", "What was the book about?"),
        ]:
            yield kind,value,other,[report,bridge,question]


def run(binary,bank,engine,*flags):
    rows=list(histories())
    assert len(rows)==len({tuple(r[-1]) for r in rows})==60
    before=snapshot(Path(bank))
    batch=''.join('\n'.join(t)+'\n\n' for _,_,_,t in rows)
    p=subprocess.run([binary,bank,engine,'roles','depth','0',*flags],input=batch,
        text=True,capture_output=True,env=dict(os.environ,CLANKER_SEARCH_STAGES='1'),
        timeout=1200,check=True)
    assert before==snapshot(Path(bank))
    stages=iter(ast.literal_eval(line[9:]) for line in p.stderr.splitlines() if line.startswith('evidence '))
    bindings=iter(line[8:].rsplit(' ',1) for line in p.stderr.splitlines() if line.startswith('binding '))
    outputs=iter(p.stdout.splitlines())
    counts=defaultdict(Counter)
    def has(text,word):
        return word in re.findall(r"[a-z]+",text.lower())
    for kind,value,other,turns in rows:
        for t in turns:
            filled,said,pool=map(ast.literal_eval,next(outputs).split('\t'))
            assert not filled
            evidence=dict(next(stages))
            if '--topic-binding' in flags:
                name,source=next(bindings)
                actual=ast.literal_eval(name),int(source)
                expected=(value,2 if kind=='reverse' else 1) if t==turns[-1] and kind in ('parallel','reverse','direct') else ('',0)
                assert actual==expected,(t,actual,expected)
            assert said==max(reversed(pool),key=lambda d:d[1],default=('',))[0]
            assert all(len(terms)==14 and abs(sum(x for _,x in terms)-s)<1e-7 for _,s,terms in pool)
        c=counts[kind]
        c.update(n=1,pull=value in evidence,alternate=other in evidence,
                 pool=any(has(d[0],value) for d in pool),won=has(said,value),
                 wrong=has(said,other),copied=said in turns)
        for i,label in enumerate(['known','used','gain','seed','closed']):
            c[label]+=bool(evidence.get(value,0)&(1<<i))
        print('decision',kind,value,evidence.get(value),repr(said),[d[0] for d in pool if has(d[0],value)][:3])
    assert next(outputs,None) is None and next(stages,None) is None and next(bindings,None) is None
    for kind,c in counts.items():
        print('total',kind,dict(c))


if __name__=='__main__':
    run(*sys.argv[1:])
