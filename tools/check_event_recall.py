"""Measure available memory separately from attribution in actual frozen replies."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_source_conversations import reported
from event_holdout_68 import cases
from check_source_holdout import QUESTION


def main():
    source = cases
    transfer = "--transfer" in sys.argv
    if transfer:
        from transfer122 import cases as source
    rows = list(source())
    assert len(rows) == len({r[0] for r in rows}) == (48 if transfer else 36)
    for _, history, question, expected in rows:
        assert history and all(s.strip() and "\n" not in s for s in [*history, question])
        assert expected is None or 1 <= expected[2] <= len(history)
    if "--drop-event" in sys.argv:
        # Deliberately erase the event. Compare against the original targets
        # to estimate the risk of treating any prior report as sufficient.
        print("Event removed. Matches indicate coincidence with original targets.")
        rows = [(label, h, QUESTION, target) for label, h, _, target in rows]
    script = "\n\n".join("\n".join([*h, q]) for _, h, q, _ in rows)
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    cmd = sys.argv[1:4] + ["roles", "reports", "--guard-reports", "--track-inquiry"]
    if "--events" in sys.argv:
        cmd.append("--bind-events")
    result = subprocess.run(cmd, input=script+"\n", text=True, check=True,
                            capture_output=True, timeout=1200)
    lines = iter(result.stdout.splitlines())
    counts = Counter()
    for label, history, question, expected in rows:
        for _ in range(len(history)+1):
            status, _, raw, text, pool = next(lines).split("\t")
        record, reply, drafts = map(ast.literal_eval, (raw, text, pool))
        active = record if record[0] else None
        answer = reported(reply)
        counts["available", "same" if active == expected else "different" if active else "empty",
               bool(expected)] += 1
        counts["tracker", status] += 1
        counts["reply", "unrecognized" if not answer else
               "correct" if expected and expected[:2] == answer else "wrong"] += 1
        counts["draft_matches"] += bool(expected and any(reported(d) == expected[:2] for d in drafts))
        counts["input_copy"] += reply.casefold() in {s.casefold() for s in [*history, question]}
        print(label, expected, active, status, repr(reply))
    assert next(lines, None) is None and snapshot(bank) == before
    assert sum(counts["reply", k] for k in ("correct", "wrong", "unrecognized")) == len(rows)
    print(len(rows), dict(counts))


if __name__ == "__main__":
    main()
