"""Replay the existing three numeric reviews on a separate frozen choice panel.

The scored rows never train the reviewer. Text printed with --inspect is
synthetic candidate output for grading only and never goes into the mind.
"""
import ast
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import sys

from check_choice_phrases import cases
from check_scope_bridge import snapshot
from choice_feedback import Feedback, inspect_row, winner
from choice_review_data import project
from contrast_scope import Comparisons


def reviewed(source):
    original = json.loads(Path(source).read_text())
    votes = json.loads(Path(__file__).with_name("choice_review_votes.json").read_text())
    model = Feedback(votes["version"])
    examples = {r["id"]: r for r in original["rows"] if r["learn"]}
    for key, stamp, preferred, other in votes["votes"]:
        model.review(original["version"], examples[key], preferred, other)
        assert model.events[key][0] == stamp
    return model


def main(binary, weights, engine, source, inspect, scoped):
    model = reviewed(source)
    records = json.loads(Path(source).read_text())["rows"]
    comparisons = Comparisons(model, {r["id"]: r for r in records if r["learn"]})
    rows = list(cases())
    env = dict(os.environ)
    for name in ("CLANKER_FOCUS_OPTIONS", "CLANKER_TRACE_OPTIONS"):
        env.pop(name, None)
    payload = "\n\n".join("\n".join(turns) for *_, turns in rows) + "\n"
    snap = snapshot(Path(weights))
    def run(mode):
        result = subprocess.run([binary, weights, engine, "roles", "choices", *mode],
                                input=payload, text=True, check=True, capture_output=True,
                                timeout=1800, env=env)
        assert snapshot(Path(weights)) == snap
        lines = result.stdout.splitlines()
        assert len(lines) == 3 * len(rows)
        return lines[2::3]
    frames = run(["--span-trace", "--read-only"])
    actual = run(["--carry-options"])
    counts = Counter()
    for i, ((form, expanded, heads, turns), trace, final) in enumerate(zip(rows, frames, actual)):
        (a, b, c, d), turn = ast.literal_eval(trace)
        active = bool(turn)
        assert active == (form not in {"report", "decline"})
        _, said, pool = map(ast.literal_eval, final.split("\t"))
        if active:
            words = turns[-1].lower().rstrip("?").split()
            pair = (words[b-1], words[d-1])
            assert pair == heads and b-a+d-c == 2 + int(expanded)
        else:
            pair = ()
        row = dict(id=i, learn=False, active=active,
                   drafts=[project(draft, pair, turns) for draft in pool])
        inspect_row(row)
        old = winner(row)
        new = comparisons.select(row) if scoped else winner(row, model)
        assert pool[old][0] == said
        if not active:
            assert old == new
            counts["controls"] += 1
            continue
        drafts = row["drafts"]
        counts.update(requests=1, changed=int(old != new), drafts=len(drafts),
                      copied=int(drafts[new]["copy"]),
                      before=int(drafts[old]["kind"] != "unnamed"),
                      after=int(drafts[new]["kind"] != "unnamed"))
        for j, draft in enumerate(drafts):
            if draft["kind"] != "unnamed" and inspect:
                print(i, j, heads, repr(pool[j][0]))
        if inspect:
            print("pick", i, old, new)
    print(dict(counts))


if __name__ == "__main__":
    main(*sys.argv[1:5], "--inspect" in sys.argv[5:], "--scoped" in sys.argv[5:])
