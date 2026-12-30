"""Matched controls for reversal of actors, places and symmetric relations."""
from collections import Counter
from pathlib import Path
import ast
import os
import re
import subprocess
import sys
import tempfile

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


def transfer(holdout, finals):
    seen = set()
    filename = "role_finals.tsv" if finals else "role_holdout.tsv" if holdout else "role_transfer.tsv"
    lines = Path(__file__).with_name(filename).read_text().splitlines()
    assert len(lines) == (32 if holdout else 24)
    for row in lines:
        term, first, same, reversed_roles, changed_action = row.split("\t")
        assert term.isalpha() and term.islower() and term not in seen
        seen.add(term)
        assert first.endswith(".") and term not in re.findall(r"[a-z]+", first.lower())
        # The panel supplies the event separately. Bind the label only on the
        # teaching turn, with the same presentation for all three conditions.
        first = f"A {term} means that {first[0].lower()}{first[1:]}"
        assert len({same, reversed_roles, changed_action}) == 3
        for group, question in zip(("same", "reversed", "changed"),
                                   (same, reversed_roles, changed_action), strict=True):
            assert question.endswith("?") and term not in re.findall(r"[a-z]+", question.lower())
            yield ("replacement" if holdout and group == "reversed" else group), group != "same", term, [
                first, f"@review\t{term}\t1\t1\ttrue", question]


def main(binary, bank, engine, *flags):
    expanded = "--extra-lessons" in flags
    holdout = "--holdout" in flags
    finals = "--finals" in flags
    independent = "--transfer" in flags or holdout or finals
    flags = [flag for flag in flags if flag not in ("--transfer", "--holdout", "--finals", "--extra-lessons")]
    rows = list(transfer(holdout, finals) if independent else probes())
    data = "\n\n".join("\n".join(turns) for *_, turns in rows)
    before = snapshot(Path(bank))
    assert before
    path = Path(__file__).with_name("naming_contrasts.tsv")
    with tempfile.TemporaryDirectory() as tmp:
        if expanded:
            training = path.read_text().strip()+"\n"+path.with_name("event_requests.tsv").read_text()
            path = Path(tmp)/"lessons.tsv"
            path.write_text(training)
        result = subprocess.run([binary, bank, engine, "roles", "volatile-baseline",
                                 "--review-terms", "--naming-trace", "--name-slot", *flags],
                                input=data+"\n", text=True, capture_output=True, check=True,
                                env=dict(os.environ, CLANKER_NAMING_CONTRASTS=str(path)), timeout=900)
    assert snapshot(Path(bank)) == before
    reviewed = result.stderr.count("reviewed true")
    print("approved", reviewed, "out of", len(rows))
    assert reviewed == len(rows), "report missed reviews separately before interpreting the scores"
    output = result.stdout.splitlines()
    assert len(output) == 2*len(rows)
    groups = {}
    outcomes = {}
    for (group, swapped, label, _), line in zip(rows, output[1::2], strict=True):
        name, source, n, said, pool, filled = map(ast.literal_eval, line.split("\t"))
        if name:
            assert name == label and source == 1 and n >= 2 and name in pool
        assert not filled
        if independent:
            # An invented label inside a longer reply still counts as leakage
            # on a negative case. Keep scoring positives as exact answers.
            emitted = label in re.findall(r"[a-z]+", said.lower())
            key = "reversed" if group == "replacement" else group
            outcomes.setdefault(label, {})[key] = emitted if swapped else said.lower() == label
            groups.setdefault((group, swapped), Counter()).update(mentioned=emitted)
        groups.setdefault((group, swapped), Counter()).update(
            cases=1, suggested=bool(name), delivered=said.lower()==label)
    if independent:
        assert len(outcomes) == (32 if holdout else 24)
        print("fully discriminated", sum(r["same"] and not r["reversed"] and not r["changed"]
                                          for r in outcomes.values()))
        for label, r in outcomes.items():
            print(label, *(int(r[k]) for k in ("same", "reversed", "changed")))
    for key, counts in groups.items():
        print(*key, dict(counts))


if __name__ == "__main__":
    main(*sys.argv[1:])
