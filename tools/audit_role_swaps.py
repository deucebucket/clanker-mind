"""Synthetic paired histories. Compare identity sensitivity without training or supplied drafts."""
import ast
from collections import Counter, defaultdict
from pathlib import Path
import re
import subprocess
import sys

from check_scope_bridge import snapshot


def words(line):
    return re.findall("[a-z]+", line.lower())


def pairs():
    for a, b in (("Claire", "Alice"), ("Jacob", "David"), ("Anna", "Maria"),
                 ("Peter", "James"), ("Rose", "Grace"), ("Victor", "Hope")):
        for state in ("happy", "sad", "angry", "afraid", "excited", "disappointed"):
            for kind, wording, question in (
                ("source", "{a} said that {b} was {s}.", "Who was described as {s}?"),
                ("quoted", '{a} told {b}, “I am {s}.”', "Who said they were {s}?"),
                ("cause", "{a} made {b} feel {s}.", "Who felt {s}?"),
                ("negation", "{a} was not {s}, but {b} was {s}.", "Who was {s}?"),
                ("correction", "{a} was {s}. Sorry, I meant {b}.", "Who was {s}?"),
            ):
                for x, y in ((a, b), (b, a)):
                    answer, other = (x, y) if kind == "quoted" else (y, x)
                    yield kind, answer.lower(), other.lower(), (
                        wording.format(a=x, b=y, s=state),
                        "The train arrived on time.", question.format(s=state))


def run(cmd, rows, flags):
    payload = "\n\n".join("\n".join(r[-1]) for r in rows) + "\n"
    out = subprocess.run(cmd + flags, input=payload, text=True, check=True,
                         capture_output=True, timeout=1800)
    lines = [tuple(map(ast.literal_eval, line.split("\t"))) for line in out.stdout.splitlines()]
    assert len(lines) == 3 * len(rows)
    return [lines[i:i + 3] for i in range(0, len(lines), 3)]


def assess(rows, results):
    groups = defaultdict(Counter)
    for i in range(0, len(rows), 2):
        a, b = results[i:i + 2]
        kind, expected, rival, history = rows[i]
        assert rows[i + 1][:3] == (kind, rival, expected)
        assert Counter(words(history[0])) == Counter(words(rows[i + 1][-1][0]))
        assert history[1:] == rows[i + 1][-1][1:]
        g = groups[kind]
        g.update(pairs=1, speaker_same=a[0][0] == b[0][0], listener_same=a[0][1] == b[0][1],
                 own_same=a[0][2] == b[0][2], first_same=a[0][3] == b[0][3],
                 final_pool_same=a[2][4] == b[2][4], final_same=a[2][3] == b[2][3])
        matched = 0
        for result, (_, target, other, turns) in zip((a, b), rows[i:i+2], strict=True):
            said, pool = result[2][3:]
            win = words(said)
            hits = [words(d) for d, _ in pool]
            hit = target in win and other not in win
            matched += hit
            g.update(pool_target_only=any(target in d and other not in d for d in hits),
                     winner_target_only=hit, rival_only=other in win and target not in win,
                     both=target in win and other in win, empty=not win,
                     whole_copy=bool(win) and any(win == words(t) for t in turns))
        g.update(both_swaps_hit=matched == 2)
        if g["pairs"] == 1:
            print(kind, "sample", repr(a[2][3]), repr(b[2][3]))
    for kind, counts in groups.items():
        print(kind, dict(counts), flush=True)


def main():
    rows = list(pairs())
    assert len(set(rows)) == len(rows) == 360
    path = Path(sys.argv[2])
    before = snapshot(path)
    assert ".words" in before
    cmd = sys.argv[1:] + ["roles", "perspective"]
    try:
        result = run(cmd, rows, [])
        assess(rows, result)
        scoped = run(cmd, rows, ["--scoped"])
        print("restricted reader changed histories", sum(a != b for a, b in zip(result, scoped, strict=True)))
        assert result == scoped, "restricted reader leaked into compound reports"
    finally:
        assert before == snapshot(path), "bank changed"


if __name__ == "__main__":
    main()
