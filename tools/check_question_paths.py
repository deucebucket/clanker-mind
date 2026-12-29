"""Probe only the experimental shadow search on synthetic histories."""
import ast
from collections import Counter
from statistics import median
import subprocess
import sys

from check_doubt import contrasts


def run():
    rows = list(contrasts())
    for verb, obj in [
        ("opened", "door"), ("repaired", "car"), ("fixed", "bike"),
        ("washed", "dog"), ("painted", "house"), ("cleaned", "room"),
        ("designed", "poster"), ("moved", "box"), ("opened", "window"),
        ("checked", "engine"), ("finished", "book"), ("rented", "apartment"),
    ]:
        q = f"Who {verb} the {obj}?"
        for name in ["Nora", "Jules"]:
            rows.append(("extra", [f"{name} {verb} the {obj}.", "I doubt it happened."],
                         q, "uncertain", []))
    turns = "\n\n".join("\n".join(["~ " + t for t in h] + [q]) for _, h, q, _, _ in rows)
    args = sys.argv[1:]
    mode = [args.pop()] if args[-1] == "local" else []
    run = subprocess.run(args + ["roles", "paths"] + mode, input=turns + "\n", text=True,
                         capture_output=True, check=True, timeout=900)
    stats = Counter()
    times = []
    observed = {}
    for (kind, history, q, target, _), line in zip(rows, run.stdout.splitlines(), strict=True):
        reason, elapsed, output = line.split("\t")
        drafts = ast.literal_eval(output)
        stats["trials"] += 1
        stats["missed_gap"] += target != reason
        if reason == "-":
            assert not drafts
            continue
        times.append(int(elapsed))
        verb, obj = q.lower().rstrip("?").split()[1::2]
        expected = {verb, obj}
        for _, text in drafts:
            assert text.endswith("?") and text.lower() != q.lower()
            assert expected.intersection(text.lower().strip("?").replace(",", "").split())
        group = "extra" if kind == "extra" else "original"
        stats[group + "_gaps"] += 1
        stats[group + "_any"] += bool(drafts)
        stats[group + "_both"] += any(expected <= set(t.lower().strip("?").replace(",", "").split())
                                      for _, t in drafts)
        # Here only the predicate and object inform the search, so different
        # names must yield exactly the same paths, independent of earlier probes.
        assert observed.setdefault(q, drafts) == drafts
    print(dict(stats), "median_us", median(times), "max_us", max(times))
    for q, drafts in observed.items():
        print(q, len(drafts), [t for _, t in drafts[:2]])


if __name__ == "__main__":
    run()
