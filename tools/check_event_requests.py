"""Test recognition of naming requests separately from final draft selection."""
import ast
from collections import Counter, defaultdict
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from check_name_direction import transfer
from check_scope_bridge import snapshot

ROOT = Path(__file__).parent


def run(binary, bank, engine):
    rows = []
    for panel, holdout, finals in [("first",False,False), ("replacement",True,False), ("exchange",False,True)]:
        for group, _, label, (intro, review, question) in transfer(holdout, finals):
            rows.append((panel, group, label, intro, review, question))
            if group == "same":
                # A visitor can repeat all the content and still be asking
                # about truth, time or the name of a person, not an event.
                event = intro.split(" means that ",1)[1][:-1]
                for kind, alternative in [
                    ("truth", f"Is it true that {event}?"),
                    ("timing", f"What time was it when {event}?"),
                    ("person", f"What is the name of the witness who reported that {event}?"),
                    ("location", f"What do you call the place where {event}?"),
                    ("venue", f"What is the name of the building in which {event}?"),
                    ("observer", f"What do you call the observer who noticed that {event}?"),
                    ("record", f"What is the name of the photograph showing that {event}?"),
                    ("indirect", f"What is the name of the witness to the following incident? {event.capitalize()}."),
                    ("explicit", f"What do you call the event where {event}?"),
                    ("unseen", f"What do you call the occurrence in which {event}?"),
                ]:
                    rows.append((panel,kind,label,intro,review,alternative))
    data = "\n\n".join("\n".join(r[3:]) for r in rows)+"\n"
    before=snapshot(Path(bank))
    assert before
    lessons=(ROOT/"naming_contrasts.tsv").read_text().strip()+"\n"
    extra=(ROOT/"event_requests.tsv").read_text()
    assert len(extra.splitlines())==32
    for name, training in [("existing",lessons),("expanded",lessons+extra),("target",lessons+extra)]:
        flags = ["--check-event-target"] if name=="target" else []
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"contrasts.tsv"
            path.write_text(training)
            env=dict(os.environ, CLANKER_NAMING_CONTRASTS=str(path),
                     CLANKER_EVENT_FORMS=str(ROOT/"event_forms.tsv"))
            result=subprocess.run([binary,bank,engine,"roles","volatile-baseline","--review-terms",
                                   "--naming-trace","--read-only",*flags], input=data, env=env,
                                  text=True,capture_output=True,timeout=900,check=True)
        assert snapshot(Path(bank))==before
        assert result.stderr.count("reviewed true")==len(rows)
        lines=result.stdout.splitlines()
        assert len(lines)==2*len(rows)
        counts=defaultdict(Counter)
        for (panel,group,label,*_),line in zip(rows,lines[1::2],strict=True):
            proposed,source,n,said,pool,filled=map(ast.literal_eval,line.split("\t"))
            assert not said and not pool and not filled
            assert not proposed or (proposed==label and source==1 and n>=2)
            counts[panel,group].update(total=1,proposed=bool(proposed))
        for k,v in counts.items():
            print(name,*k,v["proposed"],v["total"])


if __name__ == "__main__":
    run(*sys.argv[1:])
