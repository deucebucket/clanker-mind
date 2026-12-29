#!/usr/bin/env python3
"""Contrastive lessons and a disjoint, repeatable development exam for #12.

Run with the equations example and a frozen bank. Training only uses the
reviewed demonstrations below. A fresh process takes the exam from a numeric
word snapshot. Never put exam judgments or outputs into the next lesson.
"""
from collections import Counter
from itertools import product
from pathlib import Path
import argparse
import json
import random
import subprocess
import tempfile

def exercises(seed):
    rng = random.Random(seed)
    # The people and objects are absent from every lesson.
    names = ['Cleo','Asha','Tomas','Hana','Milo','Iris','Amir','June']
    things = ['valve','bridge','drum','frame','bicycle','telescope','flute','pump']
    rng.shuffle(names)
    rng.shuffle(things)
    exam = []
    for index, (name, obj) in enumerate(product(names, things)):
        second = names[(names.index(name) + 1 + index % 7) % len(names)]
        other = things[(things.index(obj) + 3) % len(things)]
        verb = rng.choice(['repaired','measured','polished','painted'])
        mod = rng.choice(['carefully','silently','slowly','quietly'])
        def frame(person, predicate, item):
            return [person.lower(),predicate,item]
        known = frame(name,verb,obj)
        exam.extend([
            ('basic',f'{name} {verb} the {obj}.',[known]),
            ('transfer',f'{name} {mod} {verb} the {obj}.',[known]),
            ('joint',f'{name} and {second} {mod} {verb} the {obj}.',
             [known,frame(second,verb,obj)]),
            ('independent',f'{name} {mod} {verb} the {obj}, and {second} fixed the {other}.',
             [known,frame(second,'fixed',other)]),
            ('swap',f'{second} {mod} {verb} the {other}, and {name} fixed the {obj}.',
             [frame(second,verb,other),frame(name,'fixed',obj)]),
            ('missing',f'{name} {mod} {verb}.',[]),
            ('denied',f'{name} never {verb} the {obj}.',[]),
            ('unseen_modifier',f'{name} swiftly {verb} the {obj}.',[known]),
        ])
    return exam

def run(binary, bank, directory, exam):
    base=['+ I repaired the clock.', '+ They measured a curtain.', '+ I polished a spoon.',
          '+ We painted a door.', '+ I fixed the gate.', '+ They checked a sail.']
    pairs=[f'I checked a sail.\tI {w} checked a sail.' for w in ('carefully','silently','slowly','quietly')]
    positive=['~ '+pair for pair in pairs]
    negative=['! '+pair for pair in pairs]
    other=['+ I folded the towel.', '+ We planted a tree.', '+ They opened a box.']
    def process(lines, load=None, save=None):
        args=[str(binary),str(bank)]
        if load: args.extend(['--load',str(load)])
        if save: args.extend(['--save',str(save)])
        result=subprocess.run(args,input='\n'.join(lines)+'\n',text=True,capture_output=True,timeout=90)
        if result.returncode:
            raise RuntimeError(result.stderr[-500:])
        return [json.loads(row) for row in result.stdout.splitlines()]
    queries=['? '+q for _,q,_ in exam]
    before=directory/'baseline'
    learned=directory/'lesson'
    probes={'prior':process(base+queries,save=before),
            'lesson':process(positive+queries,load=before,save=learned),
            'reload':process(queries,load=learned),
            'interference':process(other+queries,load=learned),
            'counterevidence':process(negative*2+queries,load=learned),
            'corrected':process(negative*2+positive*2+queries,load=learned),
            'wrong_labels':process(negative+queries,load=before)}
    assert probes['lesson']==probes['reload'], 'restart changed behavior'
    for path in (before,learned):
        rows=path.read_text().splitlines()
        assert rows[0]=='CLANKER-ROLES-1'
        for row in rows[1:]:
            role,word,a,b=row.split('\t')
            assert role in ('V','M') and word.isalpha() and a.isdigit() and b.isdigit()
        print(path.name,'word_rows',len(rows)-1)
    for phase,outputs in probes.items():
        tally={}
        assert len(outputs)==len(exam)
        for (family,_,expected),row in zip(exam,outputs):
            totals=tally.setdefault(family,Counter())
            actual=row['frames']
            totals['total']+=1
            if sorted(actual)==sorted(expected): totals['correct']+=1
            elif not actual: totals['abstain']+=1
            else: totals['wrong']+=1
        print(phase,json.dumps(tally,sort_keys=True))
    assert probes['prior']==probes['wrong_labels']
    assert probes['corrected']==probes['lesson']

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary',type=Path)
    parser.add_argument('bank',type=Path)
    parser.add_argument('--seed',type=int,default=20261229)
    args=parser.parse_args()
    print('structural development exam seed',args.seed)
    with tempfile.TemporaryDirectory() as folder:
        run(args.binary.resolve(),args.bank.resolve(),Path(folder),exercises(args.seed))
if __name__=='__main__':
    main()
