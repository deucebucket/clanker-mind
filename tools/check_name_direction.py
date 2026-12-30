"""Matched controls for reversal of actors, places and symmetric relations."""
from collections import Counter
from pathlib import Path
import ast
import os
import subprocess
import sys

from check_scope_bridge import snapshot

# Both orders must be physically plausible. Each group has its own presence.
ROWS = (
    ("dog", "chasing", "cat"), ("fox", "following", "wolf"),
    ("coach", "helping", "player"), ("child", "watching", "bird"),
    ("teacher", "greeting", "student"), ("painter", "drawing", "singer"),
    ("nurse", "visiting", "doctor"), ("guest", "thanking", "host"),
    ("cup", "above", "plate"), ("pencil", "under", "book"),
    ("box", "behind", "chair"), ("lamp", "beneath", "shelf"),
    ("cloud", "below", "plane"), ("kite", "above", "balloon"),
    ("coin", "against", "key"), ("boat", "near", "bridge"),
)


def probes():
    for i, (left, relation, right) in enumerate(ROWS):
        for reverse in (False, True):
            a, b = (right, left) if reverse else (left, right)
            label = "niver" + chr(97 + i)
            for swapped in (False, True):
                x, y = (b, a) if swapped else (a, b)
                group = "actor" if i < 8 else "location" if i < 14 else "symmetric"
                yield group, swapped, label, [
                    f"A {label} means a {a} {relation} a {b}.",
                    f"@review\t{label}\t1\t1\ttrue",
                    f"What do you call a {x} {relation} a {y}?",
                ]


def main(binary, bank, engine, *flags):
    rows = list(probes())
    data = "\n\n".join("\n".join(turns) for *_, turns in rows)
    before = snapshot(Path(bank))
    assert before
    path = Path(__file__).with_name("naming_contrasts.tsv")
    result = subprocess.run([binary, bank, engine, "roles", "volatile-baseline",
                             "--review-terms", "--naming-trace", "--name-slot", *flags],
                            input=data+"\n", text=True, capture_output=True, check=True,
                            env=dict(os.environ, CLANKER_NAMING_CONTRASTS=str(path)), timeout=900)
    assert snapshot(Path(bank)) == before
    assert result.stderr.count("reviewed true") == len(rows)
    output = result.stdout.splitlines()
    assert len(output) == 2*len(rows)
    groups = {}
    for (group, swapped, label, _), line in zip(rows, output[1::2], strict=True):
        name, source, n, said, pool, filled = map(ast.literal_eval, line.split("\t"))
        if name:
            assert name == label and source == 1 and n >= 2 and name in pool
        assert not filled
        groups.setdefault((group, swapped), Counter()).update(
            cases=1, suggested=bool(name), delivered=said.lower()==label)
    for key, counts in groups.items():
        print(*key, dict(counts))


if __name__ == "__main__":
    main(*sys.argv[1:])
