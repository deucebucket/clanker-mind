"""Verify the path from a reviewed correction to a spoken participant, offline."""
import ast
from collections import Counter
import os
import re
from pathlib import Path
import subprocess
import sys
import tempfile

from check_event_arguments import ROOT, snapshot, words


def histories():
    lines = (ROOT / 'action_revisions.tsv').read_text().splitlines()
    assert len(lines) == 16
    seen = set()
    for index, line in enumerate(lines):
        label, report, a, b = line.split('\t')
        assert label not in seen and report.endswith('.') and a != b
        seen.add(label)
        article, actor, verb, det, patient, when, noun = report[:-1].split()
        assert (article, actor, det, patient) == ('The', a, 'the', b)
        opposite = {'before': 'after', 'after': 'before'}[when]
        left = f"Who {verb} someone in the {label} event?"
        right = f"Who was {verb} in the {label} event?"
        other = f"Who {verb} someone {opposite} {noun} in the {label} event?"
        first, second = ((left, a, b), (right, b, a))
        if index % 2:
            first, second = second, first
        turns = [
            (f"A {label} means that the {a} {verb} the {b} {when} {noun}.", "teach", None),
            (first[0], "before", first[1]),
            (f"A {label} means that the {b} {verb} the {a} {when} {noun}.", "correct", None),
            (first[0], "reversed", first[2]),
            (second[0], "other_role", second[2]),
            (other, "wrong_time", None),
            (f"Who was {verb} in that event?", "implicit", a),
            (first[0], "withdrawn", None),
        ]
        assert all(not words(q).intersection({a,b}) for q,k,_ in turns if k not in ('teach','correct'))
        commands = []
        for number,(q,_,_) in enumerate(turns, 1):
            commands.append(q)
            if number == 1:
                commands.append(f"@review\t{label}\t1\t1\ttrue")
            if number == 3:
                commands.extend([f"@review\t{label}\t3\t2\ttrue",
                                 f"@review\t{label}\t1\t1\ttrue"])
            if number == 7:
                commands.append(f"@review\t{label}\t3\t3\tfalse")
        yield label, {a,b}, turns, commands


def main(binary, bank, engine, arm):
    assert arm in ('weighted', 'family')
    env = dict(os.environ, CLANKER_NAMING_CONTRASTS=str(ROOT/'naming_contrasts.tsv'),
               CLANKER_ARGUMENT_FORMS=str(ROOT/'argument_lessons.tsv'))
    env.pop('CLANKER_ACTION_SUPPORT', None)
    if arm == 'family':
        env['CLANKER_ACTION_SUPPORT'] = str(ROOT/'action_support.tsv')
    rows = list(histories())
    data = '\n\n'.join('\n'.join(cmds) for *_,cmds in rows)
    before = snapshot(Path(bank))
    assert before
    with tempfile.TemporaryDirectory() as work:
        path = Path(work)/'forms.tsv'
        path.write_text((ROOT/'event_forms.tsv').read_text().strip()+'\n'+
                        (ROOT/'event_modifiers.tsv').read_text())
        env['CLANKER_EVENT_FORMS'] = str(path)
        p = subprocess.run([binary, bank, engine, 'roles', 'volatile-baseline',
                            '--review-terms', '--argument-trace', '--score-trace',
                            '--weight-argument'], input=data+'\n', capture_output=True,
                           env=env, text=True, timeout=1200)
    assert snapshot(Path(bank)) == before
    if p.returncode:
        raise RuntimeError(p.stderr[-600:])
    reviews = [v for v in p.stderr.splitlines() if v.startswith('reviewed ')]
    assert reviews == ['reviewed true','reviewed true','reviewed false','reviewed true']*len(rows)
    totals = {}
    output = iter(p.stdout.splitlines())
    complete = 0
    fallback = Counter()
    units = Counter()
    for label, people, turns, _ in rows:
        passed = True
        for question,kind,target in turns:
            arg,source,n,scores,said,pool,filled = map(ast.literal_eval, next(output).split('\t'))
            assert len(pool) == len(scores) and not filled and (not said or said in pool)
            for score, parts in scores:
                assert len(parts) == 14 and abs(score-sum(v for _,v in parts)) < 1e-7
            if kind in ('teach','correct'):
                assert not arg
                continue
            if arg:
                assert n >= 2 and arg in pool and source == (1 if kind=='before' else 3)
            else:
                assert not source and not n
            if kind in ('wrong_time','withdrawn','implicit'):
                fallback[said] += 1
                # Count a recurring sentence at most once per reply. This
                # measures concentration, not whether the wording was helpful.
                units.update(set(re.split(r'(?<=[?!.]) +', said)))
            exact = said.lower() == target
            stray = bool((words(said) & people) - {target})
            passed &= exact if target else not arg and not stray
            totals.setdefault(kind, Counter()).update(
                rows=1, proposed=bool(arg and arg==target), wrong=bool(arg and arg!=target),
                won=exact, stray=stray, echoed=bool(said and said==question))
            print(label,kind,arg or '-',source,repr(said))
        complete += passed
    assert next(output, None) is None
    assert fallback.total() == 3*len(rows)
    print("followups", fallback.total(), "distinct", len(fallback),
          "most_common_reply", max(fallback.values()),
          "most_common_sentence", max(units.values()))
    print(arm,'complete',complete,'of',len(rows))
    for kind,count in totals.items():
        print(kind,dict(count))


if __name__ == '__main__':
    main(*sys.argv[1:])
