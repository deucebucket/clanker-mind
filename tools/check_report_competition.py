"""Compare ordinary draft selection with checked challengers on the same store."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys
from check_report_school import histories, snapshot, cases


def evaluate(args, script, flags):
    result = subprocess.run(args + ["roles", "reports", "--reports"] + flags,
                            input=script, text=True, capture_output=True, check=True, timeout=1200)
    return [tuple(map(ast.literal_eval, row.split("\t"))) for row in result.stdout.splitlines()]


def compare(args, words):
    base = Path(args[1])
    hashes = snapshot(base)
    rows = [r for r in histories(words) if r[0] in ("revision", "delay", "wrong")]
    script = "\n\n".join("\n".join(["~ "+s for s in h]+[q]) for _, h, q, _ in rows)+"\n"
    expected = evaluate(args, script, ["--read-only", "--reach", "--backoff"])
    old = evaluate(args, script, [])
    trial = evaluate(args, script, ["--compete-reports"])
    totals = Counter()
    for (kind, history, question, key), (bound, _, paths), first, second in zip(
            rows, expected, old, trial, strict=True):
        assert first[0] == second[0]
        if not paths:
            assert first == second, (kind, history, first, second)
            totals["unchanged_missing" if key else "unchanged_wrong"] += 1
            continue
        assert bound and key and first[0][:2] == key
        allowed = {text for _, text in paths}
        assert set(second[2]) == set(first[2]) | allowed, (kind, history, first, second, paths)
        assert not allowed.intersection(history+[question])
        totals.update(eligible=1, before=int(first[1] in allowed), after=int(second[1] in allowed),
                      changed=int(first[1] != second[1]), denied_wins=int(key[1] and second[1] in allowed))
        print(kind, key, first[1], "=>", second[1], "candidate", paths[0][1])
    assert hashes == snapshot(base)
    print(len(rows), dict(totals), flush=True)


if __name__ == "__main__":
    vocabulary = list(dict.fromkeys(r[0] for extra in (False, True) for r in cases(extra)))
    compare(sys.argv[1:], vocabulary)
