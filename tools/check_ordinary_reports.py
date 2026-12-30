"""Measure spontaneous reports without labels, review commands or answer hints."""
import ast
import os
import subprocess
import sys
from collections import Counter,defaultdict
from pathlib import Path
from check_event_arguments import ROOT, snapshot, words

def cases():
    data=(ROOT/'ordinary_reports.tsv').read_text().splitlines()
    assert len(data)==len(set(data))==12
    for i,row in enumerate(data):
        a,past,base,b=row.split('\t')
        active=f"The {a} {past} the {b}."
        passive=f"The {b} was {past} by the {a}."
        reverse=f"The {b} {past} the {a}."
        actor=f"Who {past} the {b}?"
        patient=f"Who did the {a} {base}?"
        wrong=f"Who {past} the {a}?"
        yield i,'active',a,b,[active,actor],a,1
        yield i,'patient',a,b,[active,patient],b,1
        yield i,'passive',a,b,[passive,actor],a,1
        yield i,'reverse',a,b,[reverse,wrong],b,1
        yield i,'wrong_role',a,b,[active,wrong],None,0
        yield i,'doubt',a,b,[active,'I may have reversed the roles.',actor],None,0
        yield i,'aside',a,b,[active,'The room is quiet today.',actor],a,1
        yield i,'conflict',a,b,[active,f"The guard {past} the {b}.",actor],None,0
        yield i,'reset',a,b,[active,'',actor],None,0
        yield i,'context',a,b,[f"After lunch, the {a} {past} the {b}.",actor],a,1
        yield i,'qualified',a,b,[[f"I heard that the {a} {past} the {b}.",
            f"Perhaps the {a} {past} the {b}.",f"The {a} never {past} the {b}.",
            f"Imagine the {a} {past} the {b}."][i%4],actor],None,0

def main(binary,bank,engine,*flags):
    rows=list(cases())
    assert len(rows)==132
    for i,kind,a,b,cmds,target,turn in rows:
        assert all(not line or line.endswith(('.','?')) for line in cmds)
        assert not target or target not in words(cmds[-1])
    data='\n\n'.join('\n'.join(r[4]) for r in rows)+'\n'
    env=dict(os.environ,CLANKER_NAMING_CONTRASTS=str(ROOT/'naming_contrasts.tsv'),
             CLANKER_ARGUMENT_FORMS=str(ROOT/'argument_lessons.tsv'),
             CLANKER_ACTION_SUPPORT=str(ROOT/'action_support.tsv'),
             CLANKER_COMMITMENT_FORMS=str(ROOT/'source_word_pairs.tsv'),
             CLANKER_EVENT_FORMS=str(ROOT/'event_forms.tsv'))
    before=snapshot(Path(bank))
    assert before and '@review' not in data
    p=subprocess.run([binary,bank,engine,'roles','volatile-baseline','--review-terms',
        '--argument-trace','--score-trace','--weight-argument','--follow-events',*flags],
        input=data,capture_output=True,text=True,env=env,timeout=1800)
    assert before==snapshot(Path(bank))
    assert not p.returncode and 'reviewed ' not in p.stderr,p.stderr[-500:]
    out=iter(p.stdout.splitlines())
    counts=defaultdict(Counter)
    for i,kind,a,b,cmds,target,turn in rows:
        for cmd in cmds:
            if cmd:
                line=next(out)
        arg,source,votes,scores,said,pool,filled=map(ast.literal_eval,line.split('\t'))
        assert len(scores)==len(pool) and not filled and (not said or said in pool)
        assert all(len(parts)==14 and abs(value-sum(x for _,x in parts))<1e-7 for value,parts in scores)
        assert (arg in pool and votes>=2 and source) if arg else (source==votes==0)
        ok=bool(arg and arg==target and source==turn)
        counts[kind].update(rows=1,bound=ok,wrong=bool(arg and not ok),exact=said.lower()==target,
            stray=bool(words(said)&({a,b,'guard'}-{target})),copy=said in cmds and bool(said))
        print(i,kind,arg or '-',source,repr(said))
    assert next(out,None) is None
    for kind,c in counts.items():
        print(kind,dict(c))
if __name__=='__main__':
    main(*sys.argv[1:])
