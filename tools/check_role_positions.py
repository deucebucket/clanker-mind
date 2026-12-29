"""Measure same spelling in context. Run the read-only role_positions example on a frozen bank."""

import ast
import math
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_scope_bridge import snapshot
from role_shift_blind import cases


def positions(binary, bank, utterances):
    path = Path(bank)
    before = snapshot(path)
    assert path.is_file() and before
    unique = list(dict.fromkeys(utterances))
    assert all(s.strip() and "\n" not in s for s in unique)
    try:
        proc = subprocess.run(
            [binary, bank],
            input="\n".join(unique) + "\n",
            text=True,
            capture_output=True,
            timeout=300,
            check=True,
        )
    finally:
        assert snapshot(path) == before
    return dict(
        zip(unique, map(ast.literal_eval, proc.stdout.splitlines()), strict=True)
    )


def relation(left, right):
    if not left or not right:
        return "open"
    if any(len(side) > 1 for side in (left, right)):
        return "mixed"
    return "same" if left == right else "shift"


def readings(rows, word, mode):
    out = set()
    for _, _, w, part, sure, noun, verb, _, odds in rows:
        if w != word:
            continue
        if mode in ("neighbors", "combined", "left", "right"):
            score = {"left": odds[0], "right": odds[1]}.get(mode, sum(odds))
            if mode == "combined" and sure and part in ("thing", "action"):
                out.add(part)
            elif abs(score) >= math.log(2):
                out.add("thing" if score > 0 else "action")
        elif mode == "dictionary":
            if noun != verb:
                out.add("thing" if noun > verb else "action")
        elif part in ("thing", "action") and (mode == "parse" or sure):
            out.add(part)
    return out


def main(binary, bank, *options):
    if options == ("--new",):
        from role_new_blind import cases as new_cases

        pairs = list(new_cases())
    else:
        assert not options
        pairs = list(cases())
    assert len(set(pairs)) == len(pairs)
    assert len(set(w for w, *_ in pairs)) >= 24
    assert Counter(t for *_, t in pairs) == {"same": 48, "shift": 48, "mixed": 12}
    parsed = positions(binary, bank, (s for _, a, b, _ in pairs for s in (a, b)))
    for word, a, b, expected in pairs:
        assert a != b
        occurrences = [sum(t[2] == word for t in parsed[s]) for s in (a, b)]
        assert (max(occurrences) > 1) == (expected == "mixed"), (
            word,
            a,
            b,
            occurrences,
        )
    for mode in (
        "dictionary",
        "parse",
        "sure",
        "left",
        "right",
        "neighbors",
        "combined",
    ):
        scores = Counter()
        for i, (word, a, b, expected) in enumerate(pairs):
            for s in (a, b):
                assert any(t[2] == word for t in parsed[s]), (word, s)
            found = relation(*(readings(parsed[s], word, mode) for s in (a, b)))
            scores[expected, found] += 1
            if mode == "combined" and found != expected:
                print(i, word, expected, found)
        print(mode, sorted(scores.items()))


if __name__ == "__main__":
    main(*sys.argv[1:])
