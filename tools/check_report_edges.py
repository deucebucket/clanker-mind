"""Locate losses before and after retrieval, keeping statement evidence separate."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import cases, snapshot


def run(args):
    path = Path(args[1])
    before = snapshot(path)
    rows = [r for extra in (False, True) for r in cases(extra) if r[-1] == "How did I say I felt?"]
    inputs = "\n\n".join("~ " + report + "\n" + q for _, _, report, q in rows)
    flags = ["roles", "reports", "--reports", "--read-only", "--edges", "--reach", "--backoff"]
    proc = subprocess.run(args + flags, input=inputs+"\n", text=True, capture_output=True,
                          check=True, timeout=450)
    output = proc.stdout.splitlines()
    assert len(output) == len(rows)*2
    results = {}
    for (word, negative, _, _), detail, row in zip(rows, output[::2], output[1::2], strict=True):
        head, cls, closure, evidence, edges = detail.split("\t")
        support, distinct, competing = ast.literal_eval(evidence)
        stop, were, felt, denial, contracted = ast.literal_eval(edges)
        bound, _, paths = map(ast.literal_eval, row.split("\t"))
        incoming = denial + contracted if negative else were + felt
        errors = []
        if head != word or closure != "Closed":
            errors.append("parse")
        if cls != "Emotional":
            errors.append("class")
        if distinct < 2 or support <= competing:
            errors.append("contexts")
        assert bool(bound) == (not errors), (detail, row)
        if not errors:
            if not incoming:
                errors.append("incoming")
            if not stop:
                errors.append("period")
            if not errors and not paths:
                errors.append("search")
        assert not paths or not errors
        reason = "+".join(errors) or "pass"
        print(word, int(negative), reason, cls, evidence, edges)
        results[word, negative] = reason
    assert before == snapshot(path)
    print(dict(Counter(results.values())))
    return results


if __name__ == "__main__":
    run(sys.argv[1:])
