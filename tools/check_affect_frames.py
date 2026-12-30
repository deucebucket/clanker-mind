"""Measure word licensing separately from structural errors in shadow analysis."""
from collections import Counter, defaultdict
from pathlib import Path
import subprocess
import sys
from check_scope_bridge import snapshot

SELF, YOU = "@speaker", "@listener"


def frame(person, word, *, source=SELF, to="-", negative=False, past=False,
          cause="-", target="-", quote=False):
    return f"{source} {to} {person} {word} {int(negative)} {int(past)} {cause} {target} {int(quote)}"


def suite():
    for w in "happy sad afraid angry proud pleased surprised excited disappointed nervous calm lonely elated anxious optimistic hopeful jealous furious".split():
        yield "basic", f"I feel {w}.", frame(SELF, w)
        yield "basic", f"You are not very {w}!", frame(YOU, w, negative=True)
        yield "basic", f"I am {w} at myself.", frame(SELF, w, target=SELF)
        yield "basic", f"I was {w} at them.", frame(SELF, w, target="?", past=True)
        for a, b in (("Claire", "Alice"), ("Jacob", "David"), ("Rose", "Hope"),
                     ("Alice", "Claire"), ("David", "Jacob"), ("Hope", "Rose")):
            x, y = a.lower(), b.lower()
            yield "reported", f"{a} said that {b} was {w}.", frame(y, w, source=x, past=True)
            yield "reported", f"{a} told {b} I am {w}.", frame(SELF, w, source=x, to=y)
            yield "reported", f"{a} told me you felt {w}.", frame(YOU, w, source=x, to=SELF, past=True)
            yield "quoted", f'{a} told {b}, “I am {w}.”', frame(x, w, source=x, to=y, quote=True)
            yield "quoted", f'{a} told {b}, "You are not {w}!"', frame(y, w, source=x, to=y, quote=True, negative=True)
            yield "quoted", f'{a} said, “{b} is {w}.”', frame(y, w, source=x, quote=True)
            yield "cause", f"{a} made {b} feel {w}.", frame(y, w, cause=x, past=True)
            yield "cause", f"{a} was {w} because of {b}.", frame(x, w, cause=y, past=True)
            yield "directed", f"{a} is {w} at {b}.", frame(x, w, target=y)
            yield "contrast", f"{a} was not {w}, but {b} was {w}.", (
                frame(x, w, negative=True, past=True) + "\t" + frame(y, w, past=True))
            for text in (
                f"{a} was {w}", f"{a} was {w}?", f"{a} was {w}...",
                f"{a} said that {b} was {w} and I was calm.",
                f"{a} did not say {b} was {w}.", f"If {a} was {w}, I left.",
                f"{a} said that {b} said I was {w}.", f'{a} told {b}, “I am {w}.',
                f'{a} said, “I am {w}?”', f'{a} told {b}, “I am {w}”',
                f"{a} was {w}. Sorry, I meant {b}.", f"{a} is {w} at.",
                f"{a} was {w} but {b} was.", f"{a} could be {w}.",
                f"{a} was {w} yesterday.", f"{a} was {w} at {b} or me.",
            ):
                yield "unsupported", text, ""


def main():
    rows = list(dict.fromkeys(suite()))
    assert len(rows) == len({t for _, t, _ in rows})
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    assert ".words" in before
    out = subprocess.run(sys.argv[1:] + ["roles", "affect-frames", "--read-only"],
                         input="".join(t + "\n" for _, t, _ in rows),
                         text=True, capture_output=True, check=True, timeout=180)
    assert before == snapshot(bank)
    groups = defaultdict(Counter)
    missing = Counter()
    errors = []
    for (kind, text, expected), result in zip(rows, out.stdout.splitlines(), strict=True):
        groups[kind]["total"] += 1
        if result == expected:
            groups[kind]["exact"] += 1
        elif not result:
            missing[expected.split()[3]] += 1
        else:
            errors.append((text, expected, result))
    print({k: dict(v) for k,v in groups.items()})
    print("abstentions", dict(missing), "errors", len(errors), errors[:3])
    assert not errors and all(v["exact"] for v in groups.values())


if __name__ == "__main__":
    main()
