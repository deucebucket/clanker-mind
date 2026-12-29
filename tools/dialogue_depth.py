"""Measure archived dialogue exposure. Print aggregate counts only.

One complete turn per nonblank line. Empty lines separate conversations.
This describes the supplied file before any current training screen. Whitespace
counts are a lower-resolution proxy for length, not the composer's tokenization.
"""

import sys
from collections import Counter
from pathlib import Path


def lengths(lines):
    turns = []
    for line in lines:
        size = len(line.split())
        if size:
            turns.append(size)
        elif turns:
            yield turns
            turns = []
    if turns:
        yield turns


def measure(lines):
    stats = Counter()
    for turns in lengths(lines):
        stats["groups"] += 1
        stats["turns"] += len(turns)
        stats["replies"] += len(turns) - 1
        stats["singletons"] += len(turns) == 1
        stats["longest_chat"] = max(stats["longest_chat"], len(turns))
        for n in (4, 8, 10, 16, 20, 30):
            stats[f"groups_{n}_plus"] += len(turns) >= n
        if len(turns) < 2:
            continue
        stats["longest_reply"] = max(stats["longest_reply"], max(turns[1:]))
        for n in (13, 23, 30, 50, 75, 100, 150, 200):
            stats[f"replies_{n}_plus"] += sum(t >= n for t in turns[1:])
        for n in (30, 50, 100):
            stats[f"both_sides_{n}_plus"] += sum(
                min(a, b) >= n for a, b in zip(turns, turns[1:])
            )
            stats[f"four_turn_runs_{n}_plus"] += sum(
                min(turns[i : i + 4]) >= n for i in range(len(turns) - 3)
            )
    assert stats["groups"] + stats["replies"] == stats["turns"]
    return stats


if __name__ == "__main__":
    with Path(sys.argv[1]).open(encoding="utf-8") as source:
        for key, value in sorted(measure(source).items()):
            print(key, value)
