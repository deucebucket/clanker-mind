"""Measure stale report retrieval before giving any candidate priority."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot


def revisions():
    q = "How did I say I felt?"
    for word in ("angry", "sad", "happy", "confident", "grateful", "tired", "worried", "proud"):
        for negative in (False, True):
            first = "I am " + ("not " if negative else "") + word + "."
            replacement = "I feel " + ("" if negative else "not ") + word + "."
            for changed in ("Actually, " + replacement, "No, " + replacement,
                            "The situation changed. " + replacement, replacement):
                yield "replace", [first, changed], q, (word, int(not negative), 2)
            for changed in ("I take that back.", "I was joking.", "I retract that.",
                            "That was a joke.", "I was quoting someone else.",
                            "I was wrong about that.", "I didn't mean that.",
                            "I feel unsure about the whole thing.", "Actually, I feel"):
                yield "withdraw", [first, changed], q, ("", 0, 0)
            for changed in ("My neighbor is sad.", "I take the bicycle back.",
                            "He was joking.", "He said I feel lonely.", "Did I say I feel sad?",
                            "I was wrong about the date.", "She told me to take that back."):
                yield "keep", [first, changed], q, (word, int(negative), 1)
            yield "unknown", [first], "How did she say I felt?", ("", 0, 0)
            yield "empty", [], q, ("", 0, 0)


def main():
    args = sys.argv[1:4]
    path = Path(args[1])
    before = snapshot(path)
    rows = list(revisions())
    script = "\n\n".join("\n".join(["~ "+s for s in h]+[q]) for _, h, q, _ in rows)
    cmd = args + ["roles", "reports", "--reports", "--read-only"] + sys.argv[4:]
    result = subprocess.run(cmd, input=script+"\n", text=True, capture_output=True,
                            check=True, timeout=450)
    totals = Counter()
    errors = Counter()
    for (kind, history, _, expected), line in zip(rows, result.stdout.splitlines(), strict=True):
        report, said, drafts = map(ast.literal_eval, line.split("\t"))
        assert not said and not drafts
        totals[kind] += 1
        if report != expected:
            errors[kind] += 1
            if errors[kind] < 3:
                print(history, report, "wanted", expected)
    assert before == snapshot(path)
    print("probes", dict(totals), "misses", dict(errors))
    if "--prefer-reports" in cmd:
        assert not errors


if __name__ == "__main__":
    main()
