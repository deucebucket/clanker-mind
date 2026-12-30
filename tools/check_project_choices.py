"""Compare both orders, competing inventories and final speech for #140."""
import ast
import re
import subprocess
import sys
from collections import Counter,defaultdict
from pathlib import Path
from check_scope_bridge import snapshot

def cases():
    for a,b,x,y,z in [
        ("make paper lanterns","paint postcards","glue","paints","blank cards"),
        ("build shelves","repair chairs","brackets","screws","wood"),
        ("bake muffins","cook pancakes","blueberries","flour","eggs"),
        ("print posters","draw maps","ink","pencils","paper"),
        ("plant roses","grow herbs","compost","soil","seeds"),
        ("sew bags","knit scarves","fabric","needles","yarn"),
        ("make necklaces","paint pictures","beads","brushes","canvas"),
        ("fold boxes","wrap gifts","cardboard","ribbon","tape"),
    ]:
        rules=f"To {a} we need {x}. To {b} we need {y} and {z}."
        for first,second in [(a,b),(b,a)]:
            offer=f"We could {first} or {second}."
            heads=tuple(s.split()[-1] for s in (first,second))
            yes=f"We have {y} and {z}. We have no {x}."
            q="Which project would you choose?"
            short=f"Which project can we finish without {x}?"
            left,right=a.split()[-1],b.split()[-1]
            attached=f"We've got {y} and {z}, but we're out of {x} for the {left}."
            for kind,turns,target in [
                ('both_resources',[offer,rules,yes+' '+q],right),
                ('reverse',[offer,rules,f"We have {x}. We have no {y}. We have {z}. "+q],left),
                ('linked',[offer,rules,attached+' '+short],right),
                ('corrected',[offer,rules,yes+' '+q,f"Actually, we have {x}. Actually, we have no {z}. Does that change your choice?"],left),
                ('partial',[offer,rules,f"We have {y}. We have no {x}. "+q],None),
                ('unsupported',[offer,attached+' '+short],None),
                ('contradiction',[offer,rules,yes+f" We have {x}. "+q],None),
                ('wrong_target',[offer,rules,attached.replace('the '+left,'the '+right)+' '+short],None),
                ('quote',[offer,'“'+rules+'”',yes+' '+q],None),
                ('withhold',[offer,rules,yes+" Keep that private. "+q],None),
            ]:
                yield kind,turns,heads,target

def run(binary,bank,engine,*flags):
    rows=list(cases())
    assert len(rows)==len({tuple(t) for _,t,*_ in rows})==160
    data='\n\n'.join('\n'.join(turns) for _,turns,*_ in rows)+'\n'
    before=snapshot(Path(bank))
    p=subprocess.run([binary,bank,engine,'roles','choices','--carry-options','--requirements',*flags],
         input=data,text=True,capture_output=True,timeout=1800,check=True)
    assert before==snapshot(Path(bank))
    lines=iter(p.stdout.splitlines())
    counts=defaultdict(Counter)
    for kind,turns,heads,target in rows:
        for turn in turns:
            pair,said,pool,proof,*extra=map(ast.literal_eval,next(lines).split('\t'))
            assert said==max(reversed(pool),key=lambda d:d[1],default=('',0,[]))[0]
            for _,score,parts in pool:
                assert len(parts)==14 and abs(sum(v for _,v in parts)-score)<1e-7
        selected,source,events=proof
        if selected:
            assert pair==(*heads,1) and source==1
            assert len(events)==6 and events[::2]==[2,2,2]
            assert sorted(events[1::2])==([3,4,4] if kind=='corrected' else [3,3,3])
        if '--choice-gaps' in flags:
            gaps,=extra
            if kind=='partial':
                last=turns[1].split(' and ')[-1].removesuffix('.')
                available=turns[2].split('.')[0].split('have ')[-1]
                missing_head=turns[1].split(' we need ')[1].split()[-1]
                assert last!=available and gaps==[(missing_head,last.replace(' ',':'),2)],(turns,gaps)
            elif kind=='unsupported':
                missing_head=turns[1].split(' for the ')[-1].split('.')[0]
                assert gaps==[(next(h for h in heads if h!=missing_head),'',1)],(turns,gaps)
            elif kind=='contradiction':
                assert len(gaps)==1 and gaps[0][1]==turns[2].split('no ')[1].split('.')[0],(turns,gaps)
            else:
                assert not gaps,(turns,gaps)
        words=set(re.findall('[a-z]+',said.lower()))
        counts[kind].update(n=1,pair=pair==(*heads,1),supported=bool(selected and selected==target),
            wrong=bool(selected and selected!=target),available=any(d[0].lower()==target for d in pool),
            exact=said.lower()==target,mentions=bool(words.intersection(heads)),copy=said in turns)
        print(kind,heads,target,pair,proof,repr(said))
    assert next(lines,None) is None
    for kind,c in counts.items():print('summary',kind,dict(c))
if __name__=='__main__':run(*sys.argv[1:])
