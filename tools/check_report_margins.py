"""Where do the best structurally supported drafts lose points?"""
from collections import Counter
import ast
from pathlib import Path
import subprocess
import sys

from check_report_school import cases, snapshot


def trace(args):
    path = Path(args[1])
    before = snapshot(path)
    reports = [r for extra in (False, True) for r in cases(extra)
               if r[-1] == "How did I say I felt?"]
    script = "\n\n".join(f"~ {text}\n{question}" for _, _, text, question in reports)+"\n"

    def replay(flags):
        run = subprocess.run(args + ["roles"] + flags, input=script, text=True,
                             capture_output=True, check=True, timeout=900)
        return [tuple(map(ast.literal_eval, s.split("\t"))) for s in run.stdout.splitlines()]

    reach = replay(["reports", "--reports", "--read-only", "--reach", "--backoff"])
    drafts = replay(["trace", "--compete-reports"])
    gaps = Counter()
    covered = won = 0
    for probe, (_, _, paths), (_, pool) in zip(reports, reach, drafts, strict=True):
        allowed = {text for _, text in paths}
        if not allowed:
            continue
        covered += 1
        assert allowed.issubset({d[0] for d in pool})
        for _, score, terms in pool:
            assert abs(sum(v for _, v in terms)-score) < 1e-8
        winner = max(reversed(pool), key=lambda d: d[1])
        best = max((d for d in reversed(pool) if d[0] in allowed), key=lambda d: d[1])
        if winner[0] in allowed:
            won += 1
            continue
        delta = {k: v - dict(best[2])[k] for k, v in winner[2]}
        assert abs(sum(delta.values()) - winner[1] + best[1]) < 1e-8
        gaps.update(delta)
        print(probe[2], winner[0], "over", best[0], round(winner[1]-best[1], 3))
    assert before == snapshot(path)
    print("available", covered, "won", won)
    print("mean winner advantage on misses", {k: round(v/(covered-won), 4) for k,v in gaps.most_common()})


if __name__ == "__main__":
    trace(sys.argv[1:])
