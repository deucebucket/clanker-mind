"""Audit offer binding separately from answer coverage and surface mentions."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_choice_agreement import probes, mentions
from check_report_paths import snapshot


def generated():
    for pair,rev,opening,direct,h,q in probes():
        yield opening, [h,q], pair[::-1] if rev else pair, 2 if direct else 1
    for pair in sorted({row[0] for row in probes()}):
        a,b=pair
        new = ("tulips","orchids") if "tea" in pair else ("coffee","tea")
        offer=f"I'm deciding between {a} and {b}."
        next_offer=f"I'm deciding between {new[0]} and {new[1]}."
        ask="Which one would you choose?"
        for label,history,expected,source in [
            ("switch", [offer,next_offer,ask],new,2),
            ("same", [f"{offer} {ask}"], pair,1),
            ("aside",[offer,"It's been quite a day.",ask],pair,1),
            ("imperative",[f"Please pick {a} or {b}."],pair,1),
            ("personal",[f"Do you prefer {a} or {b}?"],pair,1),
            ("quoted",[f'Nora said, "Do you prefer {a} or {b}?"'],None,0),
            ("other",[f"Does Nora prefer {a} or {b}?"],None,0),
            ("settled",[offer,f"I chose {a}.",ask],None,0),
            ("withdrawn",[offer,"Forget that.",ask],None,0),
            ("new_question",[offer,"How do you feel about the weather?",ask],None,0),
            ("negative",[offer,"Don't pick either one.",ask],None,0),
            ("agent",[f"Which would you choose for me, {a} or {b}?"],None,0),
            ("compound",[f"Would you choose fresh {a} or dried {b}?"],None,0),
            ("many",[f"Would you choose {a} or {b} or something else?"],None,0),
            ("clipped",[offer,f"Please choose {a} or"],None,0),
            ("partial",[f"I'm deciding between {a} and {b}",ask],None,0),
            ("reset",[ask],None,0),
        ]:
            yield label,history,expected,source


def main():
    bank=Path(sys.argv[2])
    before=snapshot(bank)
    blind="--blind" in sys.argv
    speech="--speech" in sys.argv
    if blind:
        if "--second" in sys.argv:
            from choice_second_blind import cases
        else:
            from choice_scope_blind import cases
        rows=[(*row,None) for row in cases()]
        assert len(rows)==48 and sum(bool(r[2]) for r in rows)==24
    else:
        rows=list(generated())
        assert len(rows)==696
    cmd=sys.argv[1:4]+["roles","choices"]
    if "--carry-options" in sys.argv:
        cmd.append("--carry-options")
    if not speech:
        cmd.append("--read-only")
    script="\n\n".join("\n".join(h) for _,h,_,_ in rows)
    result=subprocess.run(cmd,input=script+"\n",capture_output=True,text=True,check=True,timeout=2100)
    lines=iter(result.stdout.splitlines())
    counts,errors=Counter(),Counter()
    for label,history,expected,source in rows:
        for _ in history:
            pair,said,pool=map(ast.literal_eval,next(lines).split("\t"))
            if speech:
                assert said == max(reversed(pool),key=lambda d:d[1],default=("",0,[]))[0]
        actual=pair[:2] if pair[2] else None
        counts["asks" if expected else "control"]+=1
        if actual!=expected or (source is not None and pair[2]!=source):
            why="false" if not expected else "missing" if not actual else "wrong"
            counts[why]+=1
            errors[label]+=1
        if expected and speech:
            counts["any_option"]+=any(mentions(d[0],expected) for d in pool)
            counts["named"]+=bool(mentions(said,expected))
            counts["echo"]+=said in history
        if blind:
            print(label, expected, pair, repr(said))
    assert next(lines,None) is None and snapshot(bank)==before
    print(len(rows),dict(counts),dict(errors))
    if "--strict" in sys.argv:
        assert not errors


if __name__=="__main__":
    main()
