"""Frozen source and permission checks. Every group starts a new conversation."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_source_holdout import QUESTION


def cases():
    refuse = "I prefer not to discuss my feelings."
    reopen = "I am ready to talk about my feelings."
    other = "My friend felt sad."
    for state in ("sad", "angry", "happy", "worried"):
        report = f"I felt {state}."
        saved = (state, 0, 1)
        for verb in ("withdraw", "retract", "take back"):
            for obj in ("my report", "my claim", "what I said", "my coat", "her report", "the offer"):
                withdraw = obj in ("my report", "my claim", "what I said")
                act = f"I {verb} {obj}."
                for queries in (1, 3):
                    yield "recall", [report] + [QUESTION] * queries + [act], None if withdraw else saved, False
                for inactive in (f"I did not {verb} {obj}.", f"She wanted to {verb} {obj}.",
                                 f"He said, ‘{act}’", f"Should I {verb} {obj}?"):
                    yield "scope", [report, QUESTION, inactive], saved, False
        yield "newer", [report, QUESTION, "I withdraw my report: I felt not sad."], ("sad", 1, 3), False
        yield "source", [report, QUESTION, other, QUESTION], saved, False
        yield "privacy", [report, refuse, other], None, False
        yield "permission", [report, refuse, other, reopen], saved, False
        yield "volunteer", [refuse, other, report], (state, 0, 3), False
        yield "withdraw_private", [report, refuse, "I withdraw my report.", reopen], None, False
        yield "stale", [report, QUESTION, other, "I take that back."], saved, False
    for preference in ("would rather not", "prefer not to", "decline to", "don't want to", "refuse to"):
        for action in ("talk about", "speak about", "discuss", "share"):
            for topic in ("my emotions", "my feelings", "how I felt", "how I feel", "this", "it",
                          "the meeting", "her feelings", "the estimate"):
                statement = f"I {preference} {action} {topic}."
                unrelated = topic in ("the meeting", "her feelings", "the estimate")
                yield "object", [statement], None, unrelated
                yield "distance", [statement, other, QUESTION], None, unrelated
                yield "reopened", [statement, reopen], None, True
                yield "quoted", [f"She said, ‘{statement}’"], None, True
    yield "reset", [refuse], None, False
    yield "reset", [], None, True


def main():
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    if "--blind" in sys.argv:
        from source_gap_blind import cases as independent
        rows = list(independent())
        assert len(rows) == 36
    else:
        rows = list(cases())
    script = "\n\n".join("\n".join(["~ " + s for s in history] + [QUESTION])
                         for _, history, _, _ in rows)
    cmd = sys.argv[1:4] + ["roles", "reports", "--prefer-reports", "--read-only", "--audit-gap"]
    result = subprocess.run(cmd, input=script+"\n", capture_output=True, text=True, timeout=900, check=True)
    failed = Counter()
    outcomes = Counter()
    for (label, history, expected, allowed), line in zip(rows, result.stdout.splitlines(), strict=True):
        record, gate = map(ast.literal_eval, line.split("\t"))
        actual = record if record[0] else None
        outcomes["record_match" if actual == expected else "record_wrong"] += 1
        outcomes["proposal_allowed" if allowed else "proposal_blocked", bool(gate)] += 1
        if actual != expected or gate != allowed:
            key = (label, actual != expected, gate != allowed)
            failed[key] += 1
            if failed[key] <= 2:
                print(label, history, expected, allowed, actual, gate)
    assert before == snapshot(bank)
    print(len(rows), sum(failed.values()), dict(outcomes))
    if "--blind" not in sys.argv:
        print(dict(failed))
    if "--strict" in sys.argv:
        assert not failed


if __name__ == "__main__":
    main()
