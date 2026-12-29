"""Withhold complete combinations, while teaching each part in other frames."""
from collections import Counter
from fractions import Fraction
from pathlib import Path
import tempfile

from check_learning import answer, server

LEADS = ("Please find", "Please calculate", "Kindly find", "Kindly calculate")
TERMS = ("sum", "product", "difference", "quotient")


def expression(lead, term, a, b):
    return f"{lead} the {term} of {a} and {b}"


def oracle(op, a, b):
    return str((a + b, a * b, a - b, Fraction(a, b))[op])


def trial(folder, offset):
    stats = Counter()
    with server(folder) as ask:
        for j, lead in enumerate(LEADS):
            for i, term in enumerate(TERMS):
                if (j + i) % 4 == offset:
                    continue
                y = oracle(i, 12, 3)
                lesson = expression(lead, term, 12, 3)
                response = ask("teacher", f"{lesson} = {y}")
                assert answer(response) == y, lesson
                stats["lessons"] += 1
    with server(folder) as ask:
        for j, lead in enumerate(LEADS):
            i = (offset - j) % 4
            term = TERMS[i]
            for n in range(1, 17):
                a, b = n*113, n+12
                if n % 2:
                    a, b = b, a
                query = expression(lead, term, a, b)
                reply = ask("student", query+"?")
                if reply["reply"]["calculation"] is None:
                    stats["unresolved"] += 1
                elif answer(reply) == oracle(i,a,b):
                    stats["correct"] += 1
                else:
                    stats["wrong"] += 1
            for text in [
                expression(lead, "unseen", 301, 7),
                expression(" ".join(reversed(lead.split())), term, 301, 7),
                expression(lead, term+" "+term, 301, 7),
                expression(lead, term, 301, 7)+" and 9",
                expression(lead, term, 301, 7)+" meters",
            ]:
                control = ask("student", text+"?")
                stats["control"] += 1
                stats["activated"] += control["reply"]["calculation"] is not None
    return stats


if __name__ == "__main__":
    total = Counter()
    for fold in range(4):
        with tempfile.TemporaryDirectory() as tmp:
            total.update(trial(Path(tmp),fold))
    print(dict(total), flush=True)
    assert total["correct"] == 256 and total["wrong"] == total["unresolved"] == 0
    assert total["control"] == 80 and total["activated"] == 0
