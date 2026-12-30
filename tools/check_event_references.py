"""Freeze indirect requests across detours, ambiguity, withdrawal and chat resets."""
from collections import Counter, defaultdict
from pathlib import Path
import ast
import os
import subprocess
import sys
import tempfile
import time

from check_event_arguments import ROOT, snapshot, words


def cases():
    rows = [line.split('\t') for line in (ROOT/'event_references.tsv').read_text().splitlines()]
    assert len(rows) == len({r[0] for r in rows}) == 16
    for term,report,question,target in rows:
        assert report.endswith('.') and question.endswith('?')
        assert target in words(report) and target not in words(question)
        assert term not in words(question) | words(report)
        start = [f"A {term} means that {report[0].lower()}{report[1:]}",
                 f"@review\t{term}\t1\t1\ttrue"]
        reverse = report.split()
        if reverse[2] == 'was':
            assert reverse[4:6] == ['by','the']
            j = 6
        else:
            assert reverse[3] == 'the'
            j = 4
        people = {reverse[1],reverse[j].rstrip('.')}
        assert target in people and len(people) == 2
        reverse[1],reverse[j] = reverse[j].rstrip('.'),reverse[1]+('.' if reverse[j].endswith('.') else '')
        competing = ' '.join(reverse)
        competitor = 'A zanver means that ' + competing[0].lower()+competing[1:]
        rival = next(iter(people-{target}))
        for context, extra, expected, source in [
            ('direct', [], target, 1),
            ('detour', ['The weather has been mild all week.'], target, 1),
            ('correction', [competitor.replace('zanver',term),f"@review\t{term}\t2\t2\ttrue"],rival,2),
            ('withdrawn', [f"@review\t{term}\t1\t2\tfalse"],None,0),
            ('reset', [''], None,0),
            ('competing', [competitor,"@review\tzanver\t2\t1\ttrue",
                           f"Which of the two events, {term} or zanver, came first?"], None,0),
            ('hypothetical', ['What if the opposite happened instead?'],None,0),
            ('other_event', ['A separate event just happened across town.'],None,0),
        ]:
            yield term,context,people,expected,source,start+extra+[question]


def interruptions(fresh=False):
    panel = 'event_reconsideration.tsv' if fresh else 'event_interruptions.tsv'
    rows = [line.split('\t') for line in (ROOT/panel).read_text().splitlines()]
    assert len(rows) == len({row[0] for row in rows}) == 20
    for label,report,aside,question,answer in rows:
        assert report.endswith('.') and aside.endswith('.') and question.endswith('?')
        a,verb,det,b = report.split()[1:5]
        assert det=='the' and a!=b and label not in words(report+' '+aside+' '+question)
        people={a,b.rstrip('.')}
        assert not words(question) & people and (answer == '-' or answer in people)
        expected = None if answer == '-' else answer
        yield label, 'aside' if expected else 'unsafe', people, expected, 1 if expected else 0, [
            f"A {label} means that {report[0].lower()}{report[1:]}",
            f"@review\t{label}\t1\t1\ttrue",aside,question]


def aside_controls():
    """Compare the same safe event with and without an aside and an explicit label."""
    for fresh in (False, True):
        for label,kind,people,expected,source,cmds in interruptions(fresh):
            if kind != 'aside':
                continue
            start,review,aside,question=cmds
            named=question.replace('this event',f'the {label} event').replace('that event',f'the {label} event')
            assert label in words(named)
            for route,q in [('named',named),('indirect',question)]:
                for stage,extra in [('before',[]),('after',[aside])]:
                    yield label,stage+'_'+route,people,expected,source,[start,review,*extra,q]


def returns():
    """Compare two asides with a rival and a detour after the rival."""
    lines=(ROOT/'event_return.tsv').read_text().splitlines()
    assert len(lines)==len({line.split('\t')[0] for line in lines})==12
    for line in lines:
        label,report,q,target,first,second,rival=line.split('\t')
        assert all(x.endswith('.') for x in (report,first,second,rival)) and q.endswith('?')
        people={report.split()[1],report.split()[4]}
        assert target in people and label not in words(report) and not people & words(q)
        start=[f"A {label} means that {report[0].lower()}{report[1:]}",f"@review\t{label}\t1\t1\ttrue"]
        named=q.replace('that event',f'the {label} event').replace('this event',f'the {label} event')
        assert label in words(named)
        for kind,extra,ask,answer in [
            ('direct',[],q,target),
            ('two_asides',[first,second],q,target),
            ('rival',[first,rival,second],q,None),
            ('return_named',[first,rival,second],named,target),
        ]:
            yield label,kind,people,answer,1 if answer else 0,start+extra+[ask]


def commitments(transfer=False, detours=False, scope=False, minimal=False):
    """Separate changing the subject from changing the status of a claim."""
    reports = (ROOT/'event_references.tsv').read_text().splitlines()
    rows = (ROOT/('event_commitment_transfer.tsv' if transfer else 'event_commitments.tsv')).read_text().splitlines()
    if minimal:
        pairs = (ROOT/'event_minimal_pairs.tsv').read_text().splitlines()
        assert len(pairs) == len(set(pairs)) == 8
        rows=[]
        for line in pairs:
            left,right=line.split('\t')
            assert left.rsplit(' ',1)[0]==right.rsplit(' ',1)[0] and left!=right
            rows.extend([f'retain\t{left}',f'shift\t{right}'])
    elif scope:
        rows = (ROOT/'event_shift_scope.tsv').read_text().splitlines()
        assert [line.split('\t')[0] for line in rows] == ['shift']*12 + ['retain']*12
    elif detours:
        rows = (ROOT/'event_detours.tsv').read_text().splitlines()
        assert [line.split('\t')[0] for line in rows] == ['retain']*12 + ['shift']*12
    assert len(rows) == len(set(rows)) == (16 if minimal else 24 if detours or scope else 32)
    for i,row in enumerate(rows):
        kind, aside = row.split('\t')
        assert aside.endswith('.') and kind in ('uncertain','shift','retain','unrelated')
        # Limit this panel to ordinary subjects and supported role questions.
        label, report, question, answer = reports[[0,1,3,4,6,7,8,9,10,11,12,14][i//2 if minimal else i%12]].split('\t')
        report_words = report.rstrip('.').split()
        people = {report_words[1],report_words[6 if report_words[2]=='was' else 4]}
        assert answer in people and not people.intersection(words(aside))
        named = question.replace('this event',f'the {label} event').replace('that event',f'the {label} event')
        assert label in words(named)
        for route,q in [('named',named),('indirect',question)]:
            # On unrelated remarks only the explicit route has a fixed target.
            if kind=='unrelated' and route=='indirect':
                continue
            target = None if kind=='uncertain' or (kind=='shift' and route=='indirect') else answer
            yield str(i+1),kind+'_'+route,people,target,1 if target else 0,[
                f"A {label} means that {report[0].lower()}{report[1:]}",
                f"@review\t{label}\t1\t1\ttrue",aside,q]


def main(binary,bank,engine,*options):
    inspect_questions = '--inquiry' in options or '--source-school' in options
    options = [o for o in options if o!='--inquiry']
    panels = set(options).intersection({'--minimal', '--shift-scope', '--returns', '--detours', '--aside-controls', '--interruptions', '--fresh', '--commitments', '--novel'})
    assert len(panels) <= 1
    if '--minimal' in panels:
        rows=list(commitments(minimal=True))
    elif '--shift-scope' in panels:
        rows=list(commitments(scope=True))
    elif '--returns' in panels:
        rows=list(returns())
    elif '--detours' in panels:
        rows=list(commitments(detours=True))
    elif '--aside-controls' in panels:
        rows=list(aside_controls())
        assert len(rows)==64 and len({row[0] for row in rows})==16
    elif panels & {'--commitments','--novel'}:
        rows = list(commitments('--novel' in panels))
    elif panels:
        rows = list(interruptions('--fresh' in panels))
    else:
        rows = list(cases())
    options = [o for o in options if o not in panels]
    before = snapshot(Path(bank))
    assert before
    env = dict(os.environ,CLANKER_NAMING_CONTRASTS=str(ROOT/'naming_contrasts.tsv'),
               CLANKER_ARGUMENT_FORMS=str(ROOT/'argument_lessons.tsv'),
               CLANKER_ACTION_SUPPORT=str(ROOT/'action_support.tsv'))
    env.pop('CLANKER_COMMITMENT_FORMS',None)
    if '--source-school' in options:
        assert '--follow-events' in options
        env['CLANKER_COMMITMENT_FORMS']=str(ROOT/'source_word_pairs.tsv')
        options=[o for o in options if o!='--source-school']
        for *_,cmds in rows:
            cmds.insert(-1,'@challenge\t'+cmds[0].split()[1])
    data = '\n\n'.join('\n'.join(cmds) for *_,cmds in rows)
    start = time.monotonic()
    with tempfile.TemporaryDirectory() as d:
        forms=Path(d)/'forms.tsv'
        forms.write_text((ROOT/'event_forms.tsv').read_text().strip()+'\n'+
                         (ROOT/'event_modifiers.tsv').read_text())
        env['CLANKER_EVENT_FORMS']=str(forms)
        p=subprocess.run([binary,bank,engine,'roles','volatile-baseline','--review-terms',
                          '--argument-trace','--score-trace','--weight-argument',*options],
                         input=data+'\n',capture_output=True,text=True,env=env,timeout=1800)
    assert before==snapshot(Path(bank))
    if p.returncode:
        raise RuntimeError(p.stderr[-600:])
    assert p.stderr.count('reviewed true')==data.count('@review') and 'reviewed false' not in p.stderr
    traces=[s for s in p.stderr.splitlines() if s.startswith('challenge ')]
    if 'CLANKER_COMMITMENT_FORMS' in env:
        assert len(traces)==len(rows)
    output=iter(p.stdout.splitlines())
    by_kind=defaultdict(Counter)
    inquiry=defaultdict(Counter)
    for index,(label,kind,people,expected,turn,cmds) in enumerate(rows):
        for cmd in cmds:
            if cmd and not cmd.startswith('@'):
                line=next(output)
        arg,source,votes,scores,said,pool,filled=map(ast.literal_eval,line.split('\t'))
        assert len(scores)==len(pool) and not filled and (not said or said in pool)
        for value,parts in scores:
            assert len(parts)==14 and abs(value-sum(x for _,x in parts))<1e-7
        if arg:
            assert arg in pool and votes>=2 and source
        else:
            assert not source and not votes
        ok=bool(arg and arg==expected and source==turn)
        by_kind[kind].update(rows=1,bound=ok,wrong=bool(arg and not ok),
                             exact=said.lower()==expected,stray=bool(words(said)&(people-{expected})),
                             copied=bool(said and said in cmds))
        if traces:
            if traces[index]!='challenge None':
                assert traces[index] in {f'challenge Some((1, 1, {turn_id}))' for turn_id in range(2,len(cmds)-2)}
                assert not arg
                by_kind[kind].update(challenged=1)
        # Read the already scored pool only. This cannot add or promote a draft.
        if inspect_questions:
            term=cmds[0].split()[1].lower()
            anchors=people | {term}
            questions={d for d in pool if d.rstrip().endswith('?')}
            related={d for d in questions if words(d) & anchors}
            inquiry[kind].update(rows=1, questions=len(questions),
                                 any_question=bool(questions), anchored=bool(related),
                                 chose_question=said in questions, chose_anchor=said in related,
                                 repeated=bool(questions.intersection(cmds)))
        print(label,kind,arg or '-',source,repr(said))
    assert next(output,None) is None
    print('seconds',round(time.monotonic()-start,2))
    for kind,c in inquiry.items():
        print(kind,dict(c),file=sys.stderr)
    for kind,c in by_kind.items():
        print(kind,dict(c))


if __name__=='__main__':
    main(*sys.argv[1:])
