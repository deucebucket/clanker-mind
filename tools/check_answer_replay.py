"""Does a local answer change the actual draft winner? Compare complete histories."""
import ast
import subprocess
import sys
from collections import Counter,defaultdict
from pathlib import Path
from check_scope_bridge import snapshot


def histories():
    for opener in ["Hey, how's it going?", "Hi! How are you feeling?", "Hello, how are you?", "Hey hows it going?"]:
        for kind,reply,last in [
            ('state',"I'm fine, but you didn't answer my question.","How are you?"),
            ('state',"I'm happy. I've just made breakfast.","How are you doing?"),
            ('state',"I'm feeling good, thanks.","How's it going?"),
            ('state',"I am quite tired.","How are you feeling?"),
            ('state',"I’m not happy. It was a long morning.","How do you feel?"),
            ('state',"I'm doing well. And you?","How are you?"),
            ('unresolved',"My sister feels good.","How are you?"),
            ('unresolved',"I used to be fine.","How are you?"),
            ('unresolved',"I might be happy tomorrow.","How are you?"),
            ('different',"I'm feeling great.","What kind of music do you like?"),
            ('different',"I am tired.","How are you getting to work?"),
            ('reopen',"I'm fine.","Please ask me again."),
        ]:
            yield kind,[opener,reply,last]


def run(binary,bank,engine):
    rows=list(histories())
    assert len(rows)==len({tuple(t) for _,t in rows})==48
    before=snapshot(Path(bank))
    def replay(*flags):
        r=subprocess.run([binary,bank,engine,'roles','answer-trial',*flags],
            input='\n\n'.join('\n'.join(t) for _,t in rows)+'\n',text=True,capture_output=True,check=True,timeout=1200)
        assert before==snapshot(Path(bank))
        return iter(r.stdout.splitlines())
    old,new=replay(),replay('--answered')
    counts=defaultdict(Counter)
    for kind,turns in rows:
        same=True
        for n,t in enumerate(turns,1):
            left,right=[tuple(map(ast.literal_eval,next(lines).split('\t'))) for lines in (old,new)]
            for said,pool,sources in (left,right):
                assert said==max(reversed(pool),key=lambda d:d[1],default=('',0,[]))[0]
                for _,score,terms in pool:
                    assert len(terms)==14 and abs(sum(x for _,x in terms)-score)<1e-7
            if n==1:
                assert left[:2]==right[:2]
            c=counts[kind,n]
            c.update(n=1,changed=left[0]!=right[0],copied=right[0] in turns,answered=bool(right[2][2]),
                     old_open='?' in left[0],new_open='?' in right[0],pending=bool(right[2][0]))
            if same:
                assert len(left[1])==len(right[1])
                touched=set()
                for (a,v,x),(b,w,y) in zip(left[1],right[1]):
                    assert a==b and all(i==j or i[0]==j[0]=='repeats' for i,j in zip(x,y))
                    assert w<=v+1e-8
                    if w<v-1e-8:
                        touched.add(a)
                c.update(affected=bool(touched),old_winner=left[0] in touched,new_winner=right[0] in touched)
                if touched and c['affected']<=3:
                    print('example',kind,n,repr(left[0]),repr(right[0]),right[2])
            if left[0]!=right[0]:
                same=False
    assert next(old,None) is None and next(new,None) is None
    for k,c in counts.items():
        print('summary',k,dict(c))


if __name__=='__main__':
    run(*sys.argv[1:])
