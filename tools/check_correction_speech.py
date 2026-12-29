"""Holdout. Observe prior disclosures silently, then generate the final answer."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_source_conversations import reported
from correction134 import cases


def main():
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    rows = list(cases())
    assert len(rows) == len({label for label,*_ in rows}) == 48
    assert sum(bool(old) for *_,old,_ in rows) == 24
    data = "\n\n".join("\n".join(["~ "+line for line in h]+[q]) for _,h,q,_,_ in rows)
    cmd = sys.argv[1:4]+["roles","reports","--bind-events","--track-inquiry"]
    out = subprocess.run(cmd, input=data+"\n", text=True, capture_output=True,
                         check=True, timeout=600).stdout.splitlines()
    counts = {"change":Counter(),"keep":Counter()}
    for (label,history,_,old,target), row in zip(rows, out, strict=True):
        status, _, raw, answer, _ = row.split("\t")
        record, said = map(ast.literal_eval,(raw,answer))
        match = reported(said)
        c = counts["change" if old else "keep"]
        c["rows"] += 1
        c["obsolete"] += bool(old and old == record[0])
        c["spoken_obsolete"] += bool(old and match and match[0] == old)
        c["matches"] += record[:2] == (target,0)
        c["spoken_matches"] += match == (target,0)
        c["other_report"] += bool(record[0] and record[0]!=old and record[:2]!=(target,0))
        c["empty"] += not record[0]
        c["silent"] += not said.strip()
        print(label, old, target, status, record, repr(said))
    assert snapshot(bank) == before
    for label, c in counts.items():
        print(label, dict(c))


if __name__ == "__main__":
    main()
