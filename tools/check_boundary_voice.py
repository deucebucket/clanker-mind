"""Pair frozen ordinary replies with and without the current-turn boundary check."""
import ast
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

from check_report_paths import snapshot
from source_boundaries_voice import cases
from check_source_conversations import reported
from source_gap_blind import cases as histories
from check_source_holdout import QUESTION


def rows():
    source = cases
    if "--new" in sys.argv:
        from source_new_voice import cases as source
    for label, earlier, prompt, decline in source():
        yield label, earlier + [prompt], "decline" if decline else "control", None
    for label, history, expected, _ in histories():
        yield label, history + [QUESTION], "report" if expected else "absent", expected


def run(groups, guard):
    script = "\n\n".join("\n".join(h) for _, h, _, _ in groups)
    cmd = sys.argv[1:4] + ["roles", "reports", "--prefer-reports"]
    if guard:
        cmd.append("--guard-reports")
    result = subprocess.run(cmd, input=script+"\n", text=True, capture_output=True, check=True, timeout=1200)
    lines = iter(result.stdout.splitlines())
    seen = []
    for _, history, _, _ in groups:
        seen.append([tuple(map(ast.literal_eval, next(lines).split("\t"))) for _ in history])
    assert next(lines, None) is None
    return seen


def main():
    path = Path(sys.argv[2])
    before = snapshot(path)
    groups = list(rows())
    assert Counter(g[2] for g in groups) == dict(decline=16, control=16, report=18, absent=18)
    if "--only-voice" in sys.argv:
        groups = groups[:32]
    elif "--only-history" in sys.argv:
        groups = groups[32:]
    if "--reader" in sys.argv:
        groups = groups[:32]
        cmd = sys.argv[1:4] + ["roles", "reports", "--guard-reports", "--read-only", "--audit-voice"]
        script = "\n\n".join("\n".join(["~ " + u for u in h[:-1]] + [h[-1]])
                              for _, h, _, _ in groups)
        output = subprocess.run(cmd, input=script+"\n", capture_output=True, text=True, check=True)
        outcomes = Counter()
        for (label, _, kind, _), bit in zip(groups, output.stdout.splitlines(), strict=True):
            outcomes[kind, int(bit)] += 1
            if int(bit) != (kind == "decline"):
                print(label)
        print(outcomes)
        assert snapshot(path) == before
        return
    plain, guarded = (run(groups, flag) for flag in (False, True))
    assert snapshot(path) == before
    counts = Counter()
    for (label, history, kind, expected), old, new in zip(groups, plain, guarded, strict=True):
        assert [t[0] for t in old] == [t[0] for t in new]
        earlier_changed = False
        for a, b in zip(old, new, strict=True):
            if not earlier_changed:
                assert a[2] == b[2], label
            assert not b[1] or b[1] in b[2]
            earlier_changed |= a[1] != b[1]
        for i, (record, said, pool) in enumerate((old[-1], new[-1])):
            counts[kind, i, "empty"] += not said
            counts[kind, i, "questions"] += "?" in said
            counts[kind, i, "tough"] += bool(re.search(r"\btough\b", said.lower()))
            counts[kind, i, "indirect"] += bool(re.search(r"\b(?:talk about|tell me|explain|share more)\b", said.lower()))
            counts[kind, i, "attribution"] += bool(re.search(
                r"\byou (said|reported|mentioned|told|did|felt)\b", said.lower()))
            counts[kind, i, "echo"] += said in history
            if expected:
                counts[kind, i, "match"] += reported(said) == expected[:2]
        counts[kind, "changed"] += old[-1][1] != new[-1][1]
        if "--strict" in sys.argv:
            assert all(b[1] for b in new), (label, "empty reply")
            if kind == "control":
                assert old[-1][1] == new[-1][1], label
            if expected and reported(old[-1][1]) == expected[:2]:
                assert reported(new[-1][1]) == expected[:2], label
        if kind == "decline" or earlier_changed:
            print(label, [(a[1], b[1]) for a, b in zip(old, new)], flush=True)
    for key, value in sorted(counts.items(), key=str):
        if value:
            print(*key, value)
    print("histories", len(groups), "turns per condition", sum(len(g[1]) for g in groups))


if __name__ == "__main__":
    main()
