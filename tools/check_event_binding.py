"""Controlled actor, chronology, polarity, corrections and pending-event contrasts."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot


def cases():
    feelings = ("happy", "sad", "angry", "grateful", "nervous", "confident", "worried", "relieved")
    for obj in ("interview", "concert", "exam", "flight", "meeting", "trip"):
        for n, feeling in enumerate(feelings):
            other = feelings[(n+1) % len(feelings)]
            negative = n % 2
            state = ("not " if negative else "") + feeling
            first = f"I felt {state} about the morning {obj}."
            second = f"I felt {other} about the evening {obj}."
            a = f"How did I feel about the morning {obj}?"
            b = f"How did I feel about the evening {obj}?"
            expected = (feeling, negative, 1)
            for history, turn in (([first, second], 1), ([second, first], 2)):
                yield "order", history + [a], "Known", (feeling, negative, turn)
                yield "other", history + [b], "Known", (other, 0, 3-turn)
                yield "ambiguous", history + [f"How did I feel about the {obj}?"], None, None
            yield "time", [f"I felt {state} before the {obj}.", f"I felt {other} after the {obj}.",
                           f"How did I feel before the {obj}?"], "Known", expected
            yield "during", [f"I felt {state} during the {obj}.",
                             f"How did I feel after the {obj}?"], None, None
            yield "actor", [f"I felt {state} when Ben called Tara.",
                            "How did I feel when Tara called Ben?"], None, None
            yield "source", [first.replace("I felt", "My brother felt"), second, a], None, None
            yield "quote", [f'Sam said, "{first}"', second, a], None, None
            yield "withdraw", [first, second, "I withdraw my report.", b], None, None
            yield "preserve", [first, second, "I withdraw my report.", a], "Known", expected
            change = f"I felt {other} about the morning {obj}."
            yield "conflict", [first, change, a], None, None
            yield "correct", [first, second, "Correction, " + change, a], "Known", (other, 0, 3)
            yield "untouched", [first, second, "Correction, " + change, b], "Known", (other, 0, 2)
            yield "refuse", [first, "I prefer not to discuss my feelings.", a], "Closed", None
            yield "repeat", [a, second, a], "Waiting", None
            yield "supply", [a, second, first], "Supplied", None
            yield "wrong_tense", [a, first.replace("felt", "feel")], "Waiting", None
            yield "expire", [a, second, second, second, first], "Expired", None
            yield "fresh", [a], "Open", None


def main():
    samples = list(cases())
    before = snapshot(Path(sys.argv[2]))
    script = "\n\n".join("\n".join(history) for _, history, _, _ in samples)
    cmd = sys.argv[1:4] + ["roles", "reports", "--guard-reports", "--track-inquiry",
                           "--bind-events", "--read-only"]
    result = subprocess.run(cmd, input=script+"\n", text=True, check=True,
                            capture_output=True, timeout=1200)
    lines = iter(result.stdout.splitlines())
    failures = Counter()
    for label, history, status, expected in samples:
        for _ in history:
            event, _, raw, _, _ = next(lines).split("\t")
        record = ast.literal_eval(raw)
        actual = record if record[0] else None
        if actual != expected or (status and status != event):
            failures[label] += 1
            if failures[label] == 1:
                print(label, history, expected, status, actual, event)
    assert next(lines, None) is None and snapshot(Path(sys.argv[2])) == before
    print(len(samples), dict(failures))
    if "--strict" in sys.argv:
        assert len(samples) == 1056 and not failures


if __name__ == "__main__":
    main()
