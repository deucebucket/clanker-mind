"""Replay mixed forms with the same engine and compare the last answer to the active source."""
import ast
from collections import Counter
from pathlib import Path
import sys

from check_dialogue_search import read, run, tokens


def mixed():
    for item, prior, new in (
        ("kite", "Dova", "Ilex"),
        ("ship", "Beryl", "Cora"),
        ("pup", "Kira", "Loki"),
    ):
        first = f"My {item}'s name is {prior}."
        next_name = f"My {item} is named {new}."
        question = f"What is my {item}'s name?"
        for tag, turns, wanted in [
            ("legacy", [first], prior),
            ("updated", [first, next_name], new),
            ("description", [first, next_name, f"My {item} looks lovely."], new),
            ("reversed", [next_name, first], prior),
            ("withdrawn", [first, next_name, "I withdraw that."], None),
            ("denied", [first, next_name, f"My {item} is not named {new}."], None),
            ("quoted", [f"Here is an example. {first}"], None),
            ("uncertain", [first, f"My {item}'s name is probably {new}."], None),
            ("phone", [f"My {item} is called daily."], None),
            ("absence", [], None),
        ]:
            yield tag, turns + [question], wanted


def evaluate(source, binary, bank, engine, prefix):
    items = list(source())
    assert len(items) == len({tuple(h) for _, h, _ in items})
    def groups():
        return [(category, history, ()) for category, history, _ in items]
    if binary:
        run(binary, bank, engine, "0", prefix, "--visitor-subject", scenarios=groups)
    raw = iter(Path(prefix + ".out").read_text().splitlines())
    totals = Counter()
    for i, _, category, end, _, said, _ in read(prefix, 0, groups):
        filled = ast.literal_eval(next(raw).split("\t")[0])
        if not end:
            continue
        _, history, target = items[i]
        totals["questions"] += 1
        if target == "?":
            totals["ambiguous_owner"] += 1
            totals["ambiguous_answer"] += bool(said)
            continue
        if target:
            totals["answerable"] += 1
            outcome = "exact" if tokens(said) == tokens(target) else (
                "contains" if target.lower() in tokens(said) else "wrong" if said else "miss"
            )
        else:
            outcome = "unbacked" if said else "withheld"
        totals[outcome] += 1
        totals["lookup"] += filled
        if outcome in ("miss", "wrong", "unbacked"):
            print(i, category, outcome, repr(said))
    assert next(raw, None) is None and totals["questions"] == len(items)
    print(dict(totals))


if __name__ == "__main__":
    source = mixed
    if sys.argv[1] == "final":
        from attribute_final_blind import cases as source
    elif sys.argv[1] == "scope":
        from attribute_scope_blind import cases as source
    elif sys.argv[1] == "revision":
        from attribute_revision_blind import cases as source
    elif sys.argv[1] == "short":
        from attribute_short_blind import cases as source
    elif sys.argv[1] == "blind":
        from attribute_history_blind import cases as source
    elif sys.argv[1] != "mixed":
        raise ValueError("expected mixed, short, blind, scope, final or revision")
    if sys.argv[1] in ("short", "blind"):
        raw_rows = list(source())

        def reviewed():
            for category, turns, label in raw_rows:
                # All messages were from the same visitor. Possession must agree.
                if label and turns[0].startswith("Your "):
                    label = None
                elif label and "my" not in tokens(turns[0]):
                    label = "?"
                yield category, turns, label
        source = reviewed
    evaluate(source, *(sys.argv[2:] if len(sys.argv) == 6 else [None, None, None, sys.argv[2]]))
