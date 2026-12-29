"""Read-only name/verb contrasts. Each label is a syntactic expectation only."""
import sys
from collections import defaultdict, Counter
import subprocess

def probes():
    for person in ['Miss Havisham','Miss Bennet','Miss Eyre','Miss Pross','Miss Darcy',
                   'Miss Temple','Miss Fairfax','Miss Bingley','Miss Marple','Miss Oakvale',
                   'Charles Dickens','Jane Eyre','Elizabeth Bennet','John Smith']:
        last=person.split()[-1].lower()
        for tail,verb in [('was going on.', 'going'),('was walking outside.','walking'),
                          ('was reading quietly.','reading'),('opened the window.','opened'),
                          ('repaired the clock.','repaired'),('heard a sound.','heard')]:
            for style in (person,person.lower()):
                yield 'name',f'{style} {tail}',last,verb
        yield 'verb',f'I miss {person.split()[-1]}.','i','miss'
        yield 'verb',f'I miss {person}.','i','miss'
        yield 'verb',f'They miss {person}.','they','miss'
    for obj in ['trains','music','home','breakfast','coffee','school','reading','spring']:
        yield 'verb',f'I miss {obj}.','i','miss'
        yield 'verb',f'We miss {obj} when it is cold.','we','miss'
    for subject in ['Mira','Tomas','Hana','Omar','Jerry','Sam','Jordan','May']:
        for predicate in ['visited','watched','helped','missed']:
            yield 'other',f'{subject} {predicate} Jane while she was painting.',subject.lower(),predicate
    for name in ['May','Will','Rose','Mark','Summer','Grace','Chase','Hope','Bill']:
        yield 'collision',f'I miss {name} when it is quiet.','i','miss'
        yield 'collision',f'They miss {name} when I work.','they','miss'

def main():
    cases=list(probes())
    raw=subprocess.run(sys.argv[1:],input=''.join(s+'\n' for _,s,_,_ in cases),
                       text=True,capture_output=True,check=True,timeout=90)
    rows=raw.stdout.splitlines()
    assert len(rows)==len(cases)
    out=defaultdict(Counter)
    for (family,text,actor,verb),row in zip(cases,rows):
        a,v,new_a,new_v=row.split('\t')
        count=out[family]
        correct=(a,v)==(actor,verb)
        updated=(new_a,new_v)==(actor,verb)
        count.update(total=1,before=int(correct),after=int(updated),
                     regressions=int(correct and not updated),changed=int((a,v)!=(new_a,new_v)))
        if text in ('Miss Havisham was going on.','I miss Havisham.','miss havisham was going on.'):
            print(text,(a,v),(new_a,new_v))
    for name,counts in sorted(out.items()):
        print(name,dict(counts))
if __name__=='__main__':
    main()
