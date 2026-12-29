"""Frozen diagnostic for #140. No option focus, no ranking or learning changes."""
import ast
from collections import Counter, defaultdict
from pathlib import Path
import re
import subprocess
import sys

from check_scope_bridge import snapshot


def cases():
    for subject, left, right, modifier in (
        ("sailing", "river", "sea", "open"),
        ("hiking", "trail", "road", "old"),
        ("gardening", "rose", "tulip", "yellow"),
        ("reading", "novel", "poem", "short"),
        ("music", "piano", "guitar", "electric"),
        ("cooking", "soup", "salad", "green"),
        ("painting", "sky", "forest", "dark"),
        ("travel", "train", "bus", "local"),
    ):
        for reverse in (False, True):
            for expanded in (False, True):
                a, b = "the " + left, "the " + (modifier + " " if expanded else "") + right
                if reverse:
                    a, b = b, a
                options = f"{a} or {b}"
                heads = (right, left) if reverse else (left, right)
                for form, question in (
                    ("direct", f"Which would you choose, {options}?"),
                    ("follow", f"{options.capitalize()}?"),
                    ("repair", f"Are you sure? {options.capitalize()}?"),
                    ("report", f'Someone asked me, "Which would you choose, {options}?"'),
                    ("decline", f"Do not choose {options}."),
                ):
                    yield form, expanded, heads, (f"Let's talk about {subject}.",
                        "What would you recommend?", question)


def run(binary, weights, engine):
    rows = list(cases())
    assert len(rows) == len({row[-1] for row in rows}) == 160
    before = snapshot(Path(weights))
    data = "\n\n".join("\n".join(turns) for *_, turns in rows)
    result = subprocess.run([binary, weights, engine, "roles", "choices", "--carry-options"],
                            input=data+"\n", capture_output=True, text=True, check=True, timeout=1800)
    assert before == snapshot(Path(weights))
    lines = iter(result.stdout.splitlines())
    groups = defaultdict(Counter)
    for form, expanded, heads, turns in rows:
        for _ in turns:
            event, said, pool = map(ast.literal_eval, next(lines).split("\t"))
            for _, score, terms in pool:
                assert len(terms) == 14 and abs(sum(x for _, x in terms)-score) < 1e-8
            assert said == max(reversed(pool), key=lambda d: d[1], default=("", 0, []))[0]
        def mentions(s):
            return bool(set(heads).intersection(re.findall("[a-z]+", s.lower())))
        counts = groups[form, expanded]
        counts.update(rows=1, correct=int(event == (*heads, 3)), any_binding=int(bool(event[0])),
                      pool=int(any(mentions(d[0]) for d in pool)), winner=int(mentions(said)),
                      copied=int(said in turns), silent=int(not said))
        if mentions(said) or event[0] and event != (*heads, 3):
            print(form, expanded, heads, event, repr(said))
    assert next(lines, None) is None
    for key, counts in groups.items():
        print("summary", key, dict(counts))



def check_frames(binary, weights, engine):
    rows = list(cases())
    before = snapshot(Path(weights))
    data = "\n\n".join("\n".join(turns) for *_, turns in rows)
    result = subprocess.run([binary, weights, engine, "roles", "choices", "--span-trace", "--read-only"],
                            input=data+"\n", capture_output=True, text=True, check=True, timeout=600)
    assert snapshot(Path(weights)) == before
    lines = iter(result.stdout.splitlines())
    groups = defaultdict(Counter)
    for form, expanded, heads, turns in rows:
        for _ in turns[:2]:
            assert ast.literal_eval(next(lines)) == ([0, 0, 0, 0], 0)
        (i, j, k, end), turn = ast.literal_eval(next(lines))
        expected_turn = {"direct": 3, "follow": 2, "repair": 2}.get(form, 0)
        assert turn == expected_turn, (turns, turn)
        if turn:
            words = turns[-1].lower().rstrip("?").split()
            assert (words[j-1], words[end-1]) == heads
            assert words[j:k] == ["or", "the"]
            assert words[i-1] == "the" and end == len(words)
            assert j-i + end-k == 2 + int(expanded)
        groups[form, expanded].update(rows=1, resolved=int(bool(turn)))
    assert next(lines, None) is None
    for key, counts in groups.items():
        print("frame", key, dict(counts))


def transfer(binary, weights, engine):
    panel = Path(__file__).with_name("choice_transfer.tsv")
    rows = [tuple(line.split("\t")) for line in panel.read_text().splitlines()]
    assert len(set(rows)) == len(rows) == 48
    assert Counter(label for label, _, _ in rows) == Counter(ask=24, hold=24)
    before = snapshot(Path(weights))
    data = "\n\n".join(x + "\n" + y for _, x, y in rows)
    result = subprocess.run([binary, weights, engine, "roles", "choices", "--span-trace", "--read-only"],
                            input=data+"\n", capture_output=True, text=True, check=True, timeout=600)
    assert snapshot(Path(weights)) == before
    lines = iter(result.stdout.splitlines())
    counts = Counter()
    for n, (label, _, message) in enumerate(rows, 1):
        next(lines)
        (i, j, k, end), turn = ast.literal_eval(next(lines))
        counts[label, bool(turn)] += 1
        if turn:
            fields = message.split()
            assert 0 <= i < j < k < end <= len(fields)
            print(n, label, fields[i:j], fields[k:end], turn)
    assert next(lines, None) is None
    print("transfer", dict(counts))


if __name__ == "__main__":
    if "--transfer" in sys.argv[4:]:
        transfer(*sys.argv[1:4])
    elif "--frames" in sys.argv[4:]:
        check_frames(*sys.argv[1:4])
    else:
        run(*sys.argv[1:4])
