"""Independent position-sensitive probes for role alternatives and apposition."""
from collections import Counter,defaultdict
import json
import subprocess
import sys

def cases():
    for person in ('Merlot','Havisham','Alder','Lark','Amari','Ashby','Clay','Linden'):
        for title in ('Miss','miss'):
            head=person.lower()
            for obj in ('wine','music','coffee','spring'):
                yield 'apposition',f'I, {title} {person}, miss {obj}!', [['i','miss',obj]], [3],[[0,2]]
                yield 'two people',f'{title} {person} and I miss {obj}.', [[head,'miss',obj],['i','miss',obj]], [4],[]
                yield 'other verb',f'I, {title} {person}, enjoy {obj}.', [['i','enjoy',obj]], [3],[[0,2]]
                yield 'name target',f'I miss {title} {person}!', [['i','miss',head]], [1],[]
            yield 'open',f'I, {title} {person}, miss', [],[],[]
            yield 'denied',f'I, {title} {person}, never miss my dog.', [],[],[]
            yield 'unbalanced',f'I, {title} {person} miss my dog.', [],[],[]
            yield 'vocative',f'{title} {person}, I miss my dog.', [],[],[]
    yield 'possessive','I miss my dog.',[['i','miss','dog']],[1],[]
    yield 'compound','I miss Merlot wine!',[['i','miss','wine']],[1],[]
    yield 'lowercase','i, miss merlot, miss wine!',[['i','miss','wine']],[3],[[0,2]]
    yield 'two predicates','I miss Miss Merlot and enjoy wine.',[['i','miss','merlot'],['i','enjoy','wine']],[1,5],[]
    yield 'two clauses','Miss Merlot likes bread and I miss wine.',[['merlot','likes','bread'],['i','miss','wine']],[2,6],[]

def main():
    items=list(dict.fromkeys(t for _,t,*_ in cases()))
    teach=['+ They miss the bus.','+ We greeted Robin.','+ I enjoy a walk.','+ She likes a sandwich.']
    trials=[('verb only',teach),('contrast',teach+['~ We greeted Robin.\tWe greeted Miss Robin.'])]
    lines=[]
    for _,lessons in trials:
        lines.extend(['=']+lessons+['? '+s for s in items])
    proc=subprocess.run(sys.argv[1:],input='\n'.join(lines)+'\n',text=True,capture_output=True,timeout=90,check=True)
    answers=iter(map(json.loads,proc.stdout.splitlines()))
    for label,_ in trials:
        results={q:next(answers) for q in items}
        score=defaultdict(Counter)
        failures=[]
        seen=set()
        for group,text,frames,actions,aliases in cases():
            if text in seen: continue
            seen.add(text)
            row=results[text]
            good=(sorted(row['frames'])==sorted(frames) and row['actions']==actions and row['aliases']==aliases)
            score[group].update(total=1,exact=int(good))
            if not good and len(failures)<3: failures.append((text,row))
        print(label,len(items),json.dumps(score,sort_keys=True))
        print('misses',failures)
        for q in ['I, Miss Merlot, miss wine!', 'I miss Miss Merlot!', 'Miss Merlot and I miss wine.', 'I miss my dog.']:
            print(q,results[q])
    assert next(answers,None) is None

if __name__=='__main__': main()
