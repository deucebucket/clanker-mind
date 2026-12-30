"""#68. Compare the default, evidence only, and removal of the leading structure."""
import ast
from collections import Counter,defaultdict
import subprocess
from pathlib import Path
import sys
from check_nominal_search import extra
from check_gap_search import cases
from check_scope_bridge import snapshot


def audit(binary,bank,engine):
    # One member per order pair for competition, both orders in the main comparison.
    rows=[]
    seen=set()
    for kind,turns in [*extra(),*cases()]:
        if kind not in {'fresh','partial','contradiction','observed','unsupported'}:
            continue
        key=(kind,tuple(turns[1:]))
        if key not in seen:
            rows.append((kind,turns))
            seen.add(key)
    before=snapshot(Path(bank))
    proc=subprocess.run([binary,bank,engine,'roles','choices','--carry-options','--requirements','--nominal-search'],
        input='\n\n'.join('\n'.join(t) for _,t in rows)+'\n',text=True,capture_output=True,check=True,timeout=1200)
    assert before==snapshot(Path(bank))
    lines=iter(proc.stdout.splitlines())
    counts=defaultdict(Counter)
    witnesses=defaultdict(list)
    for kind,turns in rows:
        for _ in turns:
            pair,said,pool,proof,gaps,search=map(ast.literal_eval,next(lines).split('\t'))
        assert not proof[0] and len(gaps)==len(search)==1
        target,stock,paths=search[0]
        def structure(path):
            return path[2][:-len(target)-1].strip()
        group='inventory' if stock else 'topic'
        c=counts[group]
        c['n']+=1
        if not paths:
            continue
        assert len({structure(p) for p in paths})==len(paths)
        first=paths[0]
        # The graph score excludes the explicit preference for a polar question.
        ranked=sorted(paths,key=lambda p:(-p[1],p[2]))
        for variant,items in [('default',paths),('graph',ranked),('drop',paths[1:])]:
            if items:
                c[variant,structure(items[0])]+=1
                witnesses[group,variant].append(items[0][0])
        c['changed']+=ranked[0]!=first
        c['less_support']+=ranked[0][1]>first[1]
        c['exact_tie']+=len(paths)>1 and paths[1][1]==first[1]
        if c['n']==1:
            print('positions',group,[(structure(p),p[0],round(p[1],4)) for p in paths])
    assert next(lines,None) is None
    for k,c in counts.items():
        print('summary',k,dict(c))
    for k,v in witnesses.items():
        print('distinct noun range',k,min(v),max(v))


if __name__=='__main__':
    audit(*sys.argv[1:])
