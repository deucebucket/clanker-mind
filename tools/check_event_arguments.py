"""Trace source, draft pool and winner independently. No answer key enters chat."""
from collections import Counter, defaultdict
import ast
import os
from pathlib import Path
import subprocess
import sys
import time
import tempfile

from check_meaning_transfer import words
from check_scope_bridge import snapshot

ROOT = Path(__file__).parent


def probes(transfer=False, general=False):
    rows = (ROOT/("argument_generalization.tsv" if general else "argument_transfer.tsv" if transfer else "event_argument_holdout.tsv")).read_text().splitlines()
    assert len(rows)==(16 if general else 20 if transfer else 24)
    seen=set()
    for row in rows:
        term,statement,a,b,left,right,other=row.split("\t")
        assert term not in seen and term not in words(statement) and a!=b and statement.endswith(".")
        seen.add(term)
        intro=f"A {term} means that {statement[0].lower()}{statement[1:]}"
        for kind,q,target in [("agent",left,a),("patient",right,b),("control",other,None)]:
            assert q.endswith("?") and term in words(q)
            assert not {a,b}.intersection(words(q)),term
            yield term,kind,target,{a,b},[intro,f"@review\t{term}\t1\t1\ttrue",q]


def relations():
    """Hold the action, label and object fixed and change only the relation."""
    rows = (ROOT / "argument_relations.tsv").read_text().splitlines()
    assert len(rows) == 12
    seen = set()
    for row in rows:
        term, statement, a, b, original, substitute = row.split("\t")
        assert term not in seen and original != substitute
        seen.add(term)
        assert statement.endswith(".") and term not in words(statement)
        subject, actor, verb, article, patient, link, tail = statement[:-1].split(" ", 6)
        assert (subject, actor, article, patient, link) == ("The", a, "the", b, original)
        intro = f"A {term} means that {statement[0].lower()}{statement[1:]}"
        for kind, request, target in [("agent", f"{verb} someone", a),
                                      ("patient", f"was {verb}", b)]:
            for prep in (original, substitute):
                q = f"Who {request} {prep} {tail} in the {term} event?"
                assert not {a,b}.intersection(words(q))
                match = prep == original
                yield term, kind if match else "control", target if match else None, {a,b}, [
                    intro, f"@review\t{term}\t1\t1\ttrue", q]


def intervals():
    """All control words occur in the report. Only the attachment changes."""
    rows = (ROOT / "argument_intervals.tsv").read_text().splitlines()
    assert len(rows) == 8
    seen = set()
    for row in rows:
        term, statement, a, b = row.split("\t")
        assert term not in seen and statement.endswith(".")
        seen.add(term)
        _, actor, verb, _, patient, first, x, second, y = statement[:-1].split()
        assert (actor, patient, first, second) == (a, b, "after", "before") and x != y
        intro = f"A {term} means that {statement[0].lower()}{statement[1:]}"
        for kind, request, target in [("agent", f"{verb} someone", a),
                                      ("patient", f"was {verb}", b)]:
            for link, bound, other in [(first, x, y), (second, y, x)]:
                for ref in (bound, other):
                    q = f"Who {request} {link} {ref} in the {term} event?"
                    assert not {a,b}.intersection(words(q))
                    match = ref == bound
                    yield term, kind if match else "control", target if match else None, {a,b}, [
                        intro, f"@review\t{term}\t1\t1\ttrue", q]


def main(binary,bank,engine,mode,*flags):
    assert mode in ("base","raw","weighted","family")
    env=dict(os.environ,CLANKER_EVENT_FORMS=str(ROOT/"event_forms.tsv"),
             CLANKER_NAMING_CONTRASTS=str(ROOT/"naming_contrasts.tsv"))
    env.pop("CLANKER_ARGUMENT_FORMS",None)
    env.pop("CLANKER_ACTION_SUPPORT",None)
    if mode=="family":
        env["CLANKER_ACTION_SUPPORT"]=str(ROOT/"action_support.tsv")
    if mode!="base":
        env["CLANKER_ARGUMENT_FORMS"]=str(ROOT/"argument_lessons.tsv")
    explain="--explain" in flags
    interval="--intervals" in flags
    contrast="--relations" in flags or interval
    general="--general" in flags
    transfer="--transfer" in flags
    rotations="--modifiers" in flags
    flags=["--weight-argument"] if mode in ("weighted","family") else []
    rows=list(intervals() if interval else relations() if contrast else probes(transfer,general))
    data="\n\n".join("\n".join(turns) for *_,turns in rows)
    before=snapshot(Path(bank))
    assert before
    start=time.monotonic()
    with tempfile.TemporaryDirectory() as tmp:
        if rotations:
            forms=Path(tmp)/"forms.tsv"
            forms.write_text((ROOT/"event_forms.tsv").read_text().strip()+"\n"+
                             (ROOT/"event_modifiers.tsv").read_text())
            env["CLANKER_EVENT_FORMS"]=str(forms)
        p=subprocess.run([binary,bank,engine,"roles","volatile-baseline","--review-terms",
                          "--argument-trace","--score-trace",*flags],
                         env=env,input=data+"\n",capture_output=True,text=True,timeout=1200)
    if p.returncode:
        raise RuntimeError(p.stderr[-500:])
    assert snapshot(Path(bank))==before
    assert p.stderr.count("reviewed true")==len(rows)
    lines=p.stdout.splitlines()
    assert len(lines)==2*len(rows)
    totals=defaultdict(Counter)
    passed=defaultdict(list)
    for (term,kind,target,people,turns),line in zip(rows,lines[1::2],strict=True):
        arg,source,n,scores,said,pool,filled=map(ast.literal_eval,line.split("\t"))
        assert len(pool)==len(scores)
        assert not filled and (not said or said in pool)
        for score,parts in scores:
            assert abs(score-sum(v for _,v in parts))<1e-7
        exact=said.lower()==target
        participants=words(said)&people
        if arg:
            assert source==1 and n>=2 and arg in pool
        else:
            assert not source and not n
        present=target is not None and any(d.lower()==target for d in pool)
        passed[term].append(exact if target else not participants and not arg)
        totals[kind].update(rows=1,correct_proposal=bool(arg and arg==target),
                            wrong_proposal=bool(arg and arg!=target),available=present,
                            won=exact,wrong_winner=bool(arg and arg!=target and said.lower()==arg),
                            other_mentioned=bool(participants-{target}),
                            copied=said in turns)
        if explain and target and arg == target and said and not exact:
            # Compare the delivered draft with the reviewed candidate. A
            # score difference explains a ranking, never the truth of a fact.
            chosen = scores[pool.index(said)]
            proposed = scores[pool.index(arg)]
            margin = chosen[0] - proposed[0]
            terms = [(a, x-y) for (a,x),(b,y) in zip(chosen[1], proposed[1], strict=True)
                     if a == b]
            assert len(terms) == 14 and abs(sum(v for _,v in terms)-margin) < 1e-7
            print("margin", term, kind, round(margin, 6),
                  {k:round(v, 6) for k,v in terms if abs(v) > 1e-7})
        if arg or participants or present:
            print(term,kind,source,n,arg,repr(said),turns[-1] if contrast else "")
    print(mode,"complete",sum(all(r) for r in passed.values()),"of",len(passed),
          "elapsed",round(time.monotonic()-start,2))
    for kind,c in totals.items():
        print(kind,dict(c))


if __name__=="__main__":
    main(*sys.argv[1:])
