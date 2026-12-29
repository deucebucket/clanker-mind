"""Disposable end-to-end checks of learned operation words, order and repetition."""
from collections import Counter
from fractions import Fraction
from pathlib import Path
import random
import tempfile

from check_learning import answer, server


def wording(position, terms, a, b):
    fields = [str(a), str(b)]
    fields.insert(position, " ".join(terms))
    return " ".join(fields)


def run(folder):
    rng = random.Random(550056)
    cases = []
    counts = Counter()
    with server(folder) as ask:
        for i in range(24):
            left, right = (stem + chr(97 + i) for stem in ("nelvo", "moru"))
            position = i % 3
            for j, words in enumerate([(left, right), (right, left),
                                       (left, left, right), (right, left, left)]):
                # Rotate the interpretation. No word or position names one operation.
                op = (j + i) % 4
                y = (15, 9, 36, 4)[op]
                question = wording(position, words, 12, 3)
                before = ask("reader", question + "?")
                counts["premature"] += before["reply"]["calculation"] is not None
                result = ask("teacher", f"{question} = {y}")
                counts["lessons"] += answer(result) == str(y)
                cases.append((position, words, op))
    with server(folder) as ask:
        for i, (position, words, op) in enumerate(cases):
            a = rng.randrange(500, 50000)
            b = rng.randrange(11, 250)
            for x, y in [(a, b), (b, a), (0, a), (a, 0)]:
                wanted = (x+y, x-y, x*y, Fraction(x, y) if y else None)[op]
                turn = wording(position, words, x, y) + "?"
                got = ask("second" if i % 2 else "reader", turn)
                if wanted is None:
                    counts["invalid"] += 1
                    counts["invalid_spoken"] += answer(got) is not None
                elif got["reply"]["calculation"] is None or answer(got) is None:
                    counts["miss"] += 1
                elif answer(got) != str(wanted):
                    counts["wrong"] += 1
                else:
                    counts["exact"] += 1
            if i % 4 == 0:
                left, right = words
                for text in [wording(position, (left, right, left), a, b),
                             wording(position, (right, right, left), a, b),
                             wording(position, (left, right, right), a, b),
                             wording((position+1) % 3, words, a, b),
                             wording(position, (left,), a, b),
                             f"{left} {a} {right} {b}",
                             f"{a} {left} {right} {b} meters",
                             f"{a} {left} {right} {b}? What about {a}"]:
                    result = ask("second", text + "?")
                    counts["control"] += 1
                    counts["false_numeric"] += answer(result) is not None and result["reply"]["calculation"] is not None
    print(dict(counts), flush=True)
    assert counts["lessons"] == 96 and counts["exact"] == 360 and counts["invalid"] == 24
    assert counts["control"] == 192
    assert not any(counts[k] for k in ("premature", "miss", "wrong", "invalid_spoken", "false_numeric"))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        run(Path(directory))
