"""Paired assertions, judgments, owners and temporal scopes for #134."""
from collections import Counter
from pathlib import Path
import ast
import subprocess
import sys

from check_report_paths import snapshot


def histories():
    for prior in ("happy","sad","nervous","angry","relieved","excited","grateful","confident"):
        for event in ("rehearsal", "arrival", "reunion", "lecture", "flight", "interview"):
            fact = f"I felt {prior} about the {event}."
            question = f"How did I feel about the {event}?"
            other = "nervous" if prior != "nervous" else "sad"
            deny = f"{prior.capitalize()} isn't accurate."
            for label, update in [
                    ("reject_label", deny),
                    ("reject_description", f"{prior.capitalize()} was the wrong description."),
                    ("reject_state", f"I was not {prior}."),
                    ("reject_contracted", f"I wasn't {prior} after all."),
                    ("amend", "I must amend my account."),
                    ("admission", "I explained that incorrectly."),
                    ("replacement", f"I need to revise that: I felt {other} about the {event}."),
                    ("unknown", f"Correction, I felt glorpish about the {event}.")]:
                expected = (other,0,2) if label=="replacement" else None
                yield label, [fact,update,question], expected
            for label, update in [
                    ("elsewhere", f"I was not {prior} about the picnic."),
                    ("other_person", f"She wasn't {prior}."),
                    ("other_word", f"{other.capitalize()} isn't accurate."),
                    ("positive", f"{prior.capitalize()} is accurate."),
                    ("quote", f'Jill said, "{deny}"'),
                    ("question", f"I wasn't {prior}?"),
                    ("conditional", f"If I wasn't {prior}, I would say so."),
                    ("counterfactual", f"Imagine I was not {prior}."),
                    ("other_object", "I need to revise my itinerary."),
                    ("no_change", "I do not need to correct my wording."),
                    ("other_owner", "Marta should correct that."),
                    ("ambiguous", "I might need to revise that."),
                    ("negated_judgment", f"{prior.capitalize()} was not the wrong word."),
                    ("clipped", f"Correction, I felt {other} about the {event}"),
                    ("nonadjacent", "The cat went outside.\n"+deny)]:
                yield label, [fact,*update.splitlines(),question], (prior,0,1)
            yield "repeat_denial", [f"I felt not {prior} about the {event}.",
                                     f"I wasn't {prior}.",question], (prior,1,1)


def main():
    rows = list(histories())
    assert len(rows)==1152
    path=Path(sys.argv[2])
    before=snapshot(path)
    data="\n\n".join("\n".join(["~ "+line for line in h[:-1]]+[h[-1]]) for _,h,_ in rows)
    args=sys.argv[1:4]+["roles","reports","--bind-events","--read-only","--audit-gap"]
    result=subprocess.run(args,input=data+"\n",text=True,capture_output=True,check=True,timeout=800)
    failures=Counter()
    for (label,history,expected),line in zip(rows,result.stdout.splitlines(),strict=True):
        got=ast.literal_eval(line.split("\t")[0])
        if (got if got[0] else None)!=expected:
            if not failures[label]:
                print(label,history,expected,got)
            failures[label]+=1
    assert snapshot(path)==before
    print(len(rows),dict(failures))
    if "--strict" in sys.argv:
        assert not failures


if __name__=="__main__":
    main()
