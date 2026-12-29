"""Frozen retrieval suite. Do not infer spoken accuracy from a matching record."""
import ast
from collections import Counter, defaultdict
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_report_clauses import cases, challenges, transfer
from check_report_revisions import revisions
from check_report_transfer import probes
from check_source_holdout import cases as mixed, score
from check_source_transfer import probes as attributed
from source_conversations import cases as dialogues


def rows():
    for family in [cases, challenges, transfer, revisions, probes, mixed, attributed, dialogues]:
        for label, history, q, expected in family():
            yield family.__module__ + "." + family.__name__, label, history, q, expected


def main():
    before = snapshot(Path(sys.argv[2]))
    scenarios = list(rows())
    script = "\n\n".join("\n".join(["~ "+s for s in h]+[q]) for _, _, h, q, _ in scenarios)
    cmd = sys.argv[1:4]+["roles", "reports", "--reports", "--prefer-reports", "--read-only"]
    proc = subprocess.run(cmd, input=script+"\n", text=True, capture_output=True, check=True, timeout=900)
    totals = defaultdict(Counter)
    failures = Counter()
    for (suite, label, _, _, expected), line in zip(scenarios, proc.stdout.splitlines(), strict=True):
        record, said, pool = map(ast.literal_eval, line.split("\t"))
        assert not said and not pool
        status = score(record if record[0] else None, expected if expected and expected[0] else None)
        totals[suite][status] += 1
        if status not in ("correct", "correct_abstention", "missing"):
            failures[suite, label, status] += 1
    assert before == snapshot(Path(sys.argv[2]))
    for group, counts in totals.items():
        print(group, counts.total(), dict(counts))
    print(len(scenarios), "unsafe", dict(failures))
    if "--strict" in sys.argv:
        assert not failures


if __name__ == "__main__":
    main()
