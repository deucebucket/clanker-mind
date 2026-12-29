"""Summarize topic_trial output. Report only counts and measurements."""
import csv
import statistics
import sys
from pathlib import Path

from broad_table import KINDS, words


def compare(source, report, generated):
    with Path(report).open() as fh:
        data = list(csv.DictReader(fh))
    expected = list(range(0, len(source), 10 if generated else 1))
    if [int(row["row"]) for row in data] != expected:
        raise ValueError("incomplete or misaligned result")
    for i, row in zip(expected, data):
        src, place, _, said, *_ = source[i]
        row.update(source=src, place=int(place), said=said, long=len(words(said)),
                   felt=int(row["valence"]))
        if not generated and int(row["n"]) != 10:
            raise ValueError("expected exactly ten choices")
    if generated:
        print("Draft pools, changed winners by variant, then mean length and recitation proxy")
    else:
        print("Reference pools, correct baseline, then gains/losses for each variant")
    variants = (["deferred"] if "deferred" in data[0] else
                ["novel", "off", "prior"] + (["no_agreement"] if generated else []))
    print("group | rows |" if generated else "group | rows | correct |", " | ".join(variants))
    groups = [KINDS[0], ("people", lambda r: r["source"] == "people"),
              ("story", lambda r: r["source"] == "story"),
              ("mixed opener", lambda r: KINDS[9][1](r) and "?" in r["said"]),
              *KINDS[6:]]
    for name, match in groups:
        group = [r for r in data if match(r)]
        if not group:
            continue
        print(name, len(group), end=" | ")
        if generated:
            for key in variants:
                print(sum(r[key] != r["baseline"] for r in group), end=" | ")
            for suffix in ("words", "recites", "answers"):
                for prefix in ("old_", "new_"):
                    print(f"{statistics.mean(float(r[prefix + suffix]) for r in group):.4f}", end=" ")
        else:
            print(sum(r["baseline"] == "0" for r in group), end=" | ")
            for key in variants:
                win = sum(r["baseline"] != "0" and r[key] == "0" for r in group)
                loss = sum(r["baseline"] == "0" and r[key] != "0" for r in group)
                print(f"{win}/{loss}", end=" | ")
        print()


if __name__ == "__main__":
    _, path, reference, drafts, *timings = sys.argv
    with open(path) as fh:
        rows = [line.rstrip("\n").split("\t") for line in fh]
    if len(rows) != 5362 or any(len(row) != 14 for row in rows):
        raise ValueError("expected the 5,362-row broad development set")
    compare(rows, reference, False)
    compare(rows, drafts, True)
    for timing in timings:
        compare(rows, timing, False)
