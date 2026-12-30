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

def repairs():
    for i,kind,a,b,cmds,_,_ in cases():
        if kind!='active':
            continue
        fact,ask=cmds
        past=fact.split()[2]
        base=(ROOT/'ordinary_reports.tsv').read_text().splitlines()[i].split('\t')[2]
        ask_patient=f"Who did the {a} {base}?"
        neg=f"The {a} did not {base} the {b}."
        doubt="I may have reversed the roles."
        correction=f"Actually, the guard {past} the {b}."
        for name,middle,q,expected,source in [
            ('deny',[neg],ask,None,0),
            ('deny_patient',[neg],ask_patient,None,0),
            ('other_denial',[f"The guard did not {base} the {b}."],ask,a,1),
            ('repair_actor',[correction],ask,'guard',2),
            ('repair_patient',[f"Actually, the {a} {past} the guard."],ask_patient,'guard',2),
            ('reverse_repair',[f"Actually, the {b} {past} the {a}."],ask,None,0),
            ('after_question',[ask_patient,doubt],ask,None,0),
            ('reinstate',[doubt,fact],ask,a,3),
            ('older',['The room is warm.','It is almost noon.','We have time.','The radio is loud.','My coffee is cold.'],ask,a,1),
        ]:
            yield i,name,a,b,[fact,*middle,q],expected,source

def transfer():
    rows=(ROOT/'ordinary_transfer.tsv').read_text().splitlines()
    assert len(rows)==len(set(rows))==30
    for i,line in enumerate(rows):
        report,q,answer=line.split('\t')
        target=answer if answer!='-' else None
        assert not target or target in words(report)
        kind='short' if i<6 else 'modified' if i<12 else 'longer' if i<16 else 'paraphrase' if i<22 else 'unsupported'
        assert bool(target)==(kind!='unsupported')
        yield i,kind,None,None,[report,q],target,int(bool(target))

def details():
    rows=(ROOT/'report_details.tsv').read_text().splitlines()
    assert len(rows)==len(set(rows))==42
    for i,line in enumerate(rows):
        kind,report,q,answer=line.split('\t')
        target=answer if answer!='-' else None
        assert not target or target in words(report)
        assert bool(target)==(kind not in ('unsafe','mismatch'))
        yield i,kind,None,None,[report,q],target,int(bool(target))

def disambiguate():
    rows=(ROOT/'ordinary_disambiguation.tsv').read_text().splitlines()
    assert len(rows)==len(set(rows))==24
    for i,line in enumerate(rows):
        first,second,q,answer,n=line.split('\t')
        target=answer if answer!='-' else None
        assert bool(target)==bool(int(n))
        assert not target or target in words([first,second][int(n)-1])
        kind=(['first','second','ambiguous','mismatch'][i%4] if i<16 else
              ['withdraw','other_denial'][i%2])
        yield i,kind,None,None,[first,second,q],target,int(n)

def contrasts():
    """A correction to one event must not rewrite its neighbour."""
    for i, row in enumerate((ROOT/'ordinary_reports.tsv').read_text().splitlines()):
        a,past,base,b=row.split('\t')
        actor=f"The {a} {past} the young {b}."
        other=f"The cook {past} the old {b}."
        fix=f"Actually, the guard {past} the old {b}."
        q=f"Who {past} the young {b}?"
        old=f"Who {past} the old {b}?"
        for kind,story,ask,target,turn in [
            ('neighbour',[actor,other,fix],q,a,1),
            ('replacement',[actor,other,fix],old,'guard',3),
            ('still_ambiguous',[actor,other,fix],f"Who {past} the {b}?",None,0),
            ('separate_time',[f"The {a} {past} the {b} after work.",
                              f"The {a} {past} the cook before work.",
                              f"Actually, the {a} {past} the guard before work."],
                              f"Who did the {a} {base} after work?",b,1),
            ('same_time',[f"The {a} {past} the {b} after work.",
                          f"Actually, the {a} {past} the guard after work."],
                          f"Who {past} the {b} after work?",None,0),
        ]:
            yield i,kind,a,b,[*story,ask],target,turn

def followups():
    """New actions, both directions and loss of the old frame."""
    for i,row in enumerate((ROOT/'ordinary_reports.tsv').read_text().splitlines()):
        a,past,base,b=row.split('\t')
        first=f"The {a} {past} the {b} before lunch."
        second=f"The cook {past} the {b} after lunch."
        third=f"The {a} {past} the tailor after lunch."
        who=f"Who {past} the {b} before lunch?"
        whom=f"Who did the {a} {base} before lunch?"
        switch=['How about after lunch?', 'What about after lunch?'][i%2]
        for kind,story,ask,target,n in [
            ('actor_shift',[first,second,who],switch,'cook',2),
            ('recipient_shift',[first,third,whom],switch,'tailor',2),
            ('return_shift',[first,second,who,switch],"What about before lunch?",a,1),
            ('no_question',[first,second],switch,None,0),
            ('changed_subject',[first,second,who,"Do you like the music?"],switch,None,0),
            ('reset_frame',[first,second,who,""],switch,None,0),
            ('other_scope',[first,second,who],"How about after breakfast?",None,0),
            ('competition',[first,second,f"The guard {past} the {b} after lunch.",who],switch,None,0),
            ('withdrawn',[first,second,f"The cook did not {base} the {b} after lunch.",who],switch,None,0),
            ('not_a_request',[first,second,who],"Did they eat after lunch?",None,0),
        ]:
            yield i,kind,a,b,[*story,ask],target,n

def shift_transfer():
    rows=(ROOT/'shift_transfer.tsv').read_text().splitlines()
    assert len(rows)==len(set(rows))==24
    for i,line in enumerate(rows):
        kind,first,second,ask,short,target,n=line.split('\t')
        target=None if target=='-' else target
        assert bool(target)==bool(int(n))
        assert not target or target in words([first,second][int(n)-1])
        yield i,kind,None,None,[first,second,ask,short],target,int(n)

def paragraphs():
    """Hold event words fixed across paragraph boundaries, denials and doubt."""
    for i,row in enumerate((ROOT/'ordinary_reports.tsv').read_text().splitlines()):
        a,past,base,b=row.split('\t')
        first=f"The {a} {past} the {b} inside the hall."
        second=f"The tailor {past} the {b} outside the hall."
        q=f"Who {past} the {b} inside the hall?"
        r=f"Who {past} the {b} outside the hall?"
        both=first+' '+second
        doubt="I may have reversed the roles."
        for kind,story,ask,target in [
            ('first_clause',[both],q,a),
            ('second_clause',[both],r,'tailor'),
            ('reverse_order',[second+' '+first],q,a),
            ('switch',[both,q],'What about outside the hall?','tailor'),
            ('keep_neighbour',[both,r,doubt],q,a),
            ('doubted',[both,r,doubt],r,None),
            ('ambiguous',[both],f"Who {past} the {b}?",None),
            ('withdrawal',[both+' I made that up.'],q,None),
            ('quotation',[f'“{first}” {second}'],q,None),
            ('condition',[first+' If that happened, I missed it.'],q,None),
            ('clipped',[first+' The tailor was.'],q,None),
            ('denial',[first+f" The {a} did not {base} the {b} inside the hall."],q,None),
        ]:
            yield i,kind,a,b,story+[ask],target,int(bool(target))

def observation():
    """Distinguish a speaker's firsthand report from imagination and hearsay."""
    for i,row in enumerate((ROOT/'ordinary_reports.tsv').read_text().splitlines()):
        a,past,base,b=row.split('\t')
        q=f"Who {past} the {b} inside the hall?"
        r="How about outside the hall?"
        side=f"the {a} {base} the {b} inside the hall."
        other=f"Outside, the tailor {past} the same {b}."
        opener=['I watched','I saw'][i%2]
        direct=f"{opener} {side}"
        story=f"{direct} {other}"
        for kind,start,ask,target in [
            ('observed',[direct],q,a),
            ('paired',[story],q,a),
            ('linked',[story,q],r,'tailor'),
            ('third_party',[f"The manager watched {side}"],q,None),
            ('imagination',[f"I imagined {side}"],q,None),
            ('negative',[f"I did not see {side}"],q,None),
            ('conditional',[f"If I saw {side}"],q,None),
            ('retracted',[story+' I made that up.'],q,None),
            ('unresolved',[direct+f" Outside, the tailor {past} the same farmer."],q,None),
        ]:
            if kind=='unresolved' and b=='farmer':
                raise ValueError('Ambiguous test')
            yield i,kind,a,b,start+[ask],target,int(bool(target))

def asides():
    """Preserve the request across appraisals, refuse unsupported qualifications."""
    for i,row in enumerate((ROOT/'ordinary_reports.tsv').read_text().splitlines()):
        a,past,base,b=row.split('\t')
        q=f"Who {past} the {b} inside the hall?"
        story=f"I saw the {a} {base} the {b} inside the hall. Outside, the tailor {past} the same {b}."
        opinion=["It was a friendly moment.","It was a quiet evening.","That was a difficult morning.",
                 "That was an awkward meeting.","It was a lovely encounter.","That was a pleasant surprise."][i%6]
        for kind,lead,ask,target in [
            ('comment',opinion,q,a),
            ('switch',opinion+' '+q,'How about outside the hall?','tailor'),
            ('uncertain','I may have reversed the roles.',q,None),
            ('false','That was an invented story.',q,None),
            ('fantasy','It was a strange dream.',q,None),
            ('hedged','It was a possible event.',q,None),
            ('other_report',f'The teacher {past} the {b} inside the hall.',q,None),
            ('private','Please do not tell anyone.',q,None),
        ]:
            turns=[story,lead,ask] if kind=='switch' else [story,lead+' '+ask]
            yield i,kind,a,b,turns,target,int(bool(target))

def paragraph_transfer():
    rows=(ROOT/'paragraph_transfer.tsv').read_text().splitlines()
    assert len(rows)==len(set(rows))==24
    for i,line in enumerate(rows):
        kind,story,q,target=line.split('\t')
        target=None if target=='-' else target
        assert not target or target in words(story)
        yield i,kind if target else 'control',None,None,[story,q],target,int(bool(target))

def main(binary,bank,engine,*flags):
    panels={'--paragraph-transfer':(paragraph_transfer,24),'--asides':(asides,96),'--observation':(observation,108),'--paragraphs':(paragraphs,144),'--shifts':(shift_transfer,24),
            '--followups':(followups,120),'--contrasts':(contrasts,60),
            '--disambiguate':(disambiguate,24),'--details':(details,42),
            '--repairs':(repairs,108),'--transfer':(transfer,30)}
    selected=[f for f in flags if f in panels]
    assert len(selected)<=1
    panel,count=panels[selected[0]] if selected else (cases,132)
    flags=[f for f in flags if f not in panels]
    rows=list(panel())
    assert len(rows)==count
    track=panel in (cases,repairs,contrasts,followups,paragraphs,observation,asides)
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
    p=subprocess.run([binary,bank,engine,'roles','ordinary-trial','--review-terms',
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
            stray=bool(track and words(said)&({a,b,'guard'}-{target})),copy=said in cmds and bool(said))
        print(i,kind,arg or '-',source,repr(said))
    assert next(out,None) is None
    for kind,c in counts.items():
        if not track:
            del c["stray"]
        print(kind,dict(c))
if __name__=='__main__':
    main(*sys.argv[1:])
