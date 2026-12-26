#!/usr/bin/env python3
"""Make a set of remarks the mind never heard, for the broad test.

Talks are text files, a line for each turn and a blank line between talks.
A talk is left out if any line longer than 25 letters was heard before, or any
line longer than 12 is in a file kept back for a final test.

    python3 tools/broad_set.py --heard heard.txt --keep-out final.tsv \\
        --talks people=people.txt --talks story=story.txt > broad.tsv

Keep the talks and the set out of the repository.
"""
import argparse
import random
import re
import sys

EACH = 3000


def key(line):
    return " ".join(re.findall(r"[a-z0-9]+", line.lower()))


def talks(path):
    with open(path, encoding="utf-8") as f:
        for talk in f.read().split("\n\n"):
            lines = [" ".join(line.split()) for line in talk.split("\n") if line.strip()]
            if len(lines) > 1:
                yield lines


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--heard", action="append", required=True, help="what the mind was taught")
    ap.add_argument("--keep-out", action="append", default=[], help="a set kept for a final test")
    ap.add_argument("--talks", action="append", required=True, metavar="NAME=FILE")
    ap.add_argument("--seed", type=int, default=2026)
    args = ap.parse_args()
    heard = {key(line) for path in args.heard for line in open(path, encoding="utf-8")}
    kept = {key(part) for path in args.keep_out for line in open(path, encoding="utf-8")
            for part in re.split(r'[\t"]|\\n', line)}
    kept.discard("")

    def known(line):
        k = key(line)
        return (len(k) > 25 and k in heard) or (len(k) > 12 and k in kept)

    rng = random.Random(args.seed)
    for name, path in (t.split("=", 1) for t in args.talks):
        new = [t for t in talks(path) if not any(map(known, t))]
        rng.shuffle(new)
        others = [line for t in new[:20000] for line in t[1:] if key(line)]
        if len(set(others)) < 20:
            sys.exit(f"{name}: too few new talks to make a set")
        made = 0
        for lines in sorted(new, key=lambda t: len(t) < 4):
            if made >= EACH:
                break
            for i in rng.sample(range(1, len(lines)), min(2 if len(lines) > 3 else 1, len(lines) - 1)):
                if not key(lines[i]) or not key(lines[i - 1]):
                    continue
                replies = [lines[i]]
                while len(replies) < 10:
                    other = rng.choice(others)
                    if other not in replies:
                        replies.append(other)
                print(name, i, "\x1f".join(lines[:i - 1]), lines[i - 1], *replies, sep="\t")
                made += 1
        print(f"{name}: {len(new)} talks never heard, {made} remarks", file=sys.stderr)


if __name__ == "__main__":
    main()
