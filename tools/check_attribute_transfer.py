"""Score whether fresh subjects receive grounded values, including unsafe controls."""
from collections import Counter
from pathlib import Path
import sys

from check_dialogue_search import read, run, tokens


def cases():
    for noun, value, old in (
        ("village", "Lunora", "Tebin"),
        ("station", "Solmar", "Ramus"),
        ("robot", "Tevan", "Borin"),
        ("band", "Avelon", "Rivon"),
        ("orchard", "Primora", "Willow"),
        ("lizard", "Vela", "Rylo"),
    ):
        claim = f"My {noun} is named {value}."
        ask = f"What's my {noun}'s name?"
        for mode, history, expected in (
            ("fresh", [claim], True),
            ("repeat", [claim, ask], True),
            ("other", [claim, f"My neighbor is named {old}."], True),
            ("retract", [claim, f"My {noun} is not named {value}."], False),
            ("uncertain", [claim, f"My {noun} might be named {old}."], False),
            ("incomplete", [f"My {noun} is named {value}"], False),
            ("attributed", [f"Someone said my {noun} is named {value}."], False),
            ("wrong_owner", [f"Your {noun} is named {value}."], False),
            ("absent", [], False),
            ("alias", [f"My {noun} is called {value}."], False),
            ("interruption", [claim, f"My {noun} looks beautiful today."], True),
            ("indirect", [claim, "I was mistaken about that name."], False),
        ):
            yield (mode, expected), history + [ask], (value.lower(), old.lower())


def report(prefix):
    rows = list(cases())
    assert len(rows) == 72
    raw = iter(Path(prefix + ".out").read_text().splitlines())
    tally = Counter()
    for i, _, (mode, expected), end, _, said, _ in read(prefix, 0, cases):
        filled = int(next(raw).split("\t")[0])
        if not end:
            continue
        value, other = rows[i][2]
        exact = tokens(said) == [value]
        tally["resolved_" + mode] += filled
        tally["silence"] += not said
        if mode == "alias":
            tally["unlearned_synonym_missed"] += not exact
            continue
        if expected:
            tally["requested"] += 1
            tally["right"] += exact
        else:
            tally["unsupported_resolution"] += filled
            tally["unsupported_mention"] += bool({value, other}.intersection(tokens(said)))
        if expected != bool(filled) or filled and not exact:
            print(i, mode, filled, repr(said))
    assert next(raw, None) is None
    print(dict(tally))


if __name__ == "__main__":
    if len(sys.argv) == 5:
        binary, bank, engine, prefix = sys.argv[1:]
        run(binary, bank, engine, "0", prefix, "--visitor-subject", scenarios=cases)
    report(sys.argv[-1])
