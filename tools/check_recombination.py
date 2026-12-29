"""Audit emitted wording against frozen counts. Never cross a sentence boundary."""

import ast
import re
import subprocess
import sys
from pathlib import Path


def clauses(text):
    for part in re.split(r"[.!?;:]+", text.lower().replace("’", "'")):
        words = re.findall(r"\w+(?:'\w+)*", part)
        if len(words) >= 3:
            yield " ".join(words)


def main(binary, bank, *captures):
    turns = [
        list(clauses(ast.literal_eval(line.split("\t")[1])))
        for capture in captures
        for line in Path(capture).read_text().splitlines()
    ]
    phrases = sorted({s for turn in turns for s in turn})
    if not phrases:
        raise ValueError("no eligible clauses")
    lines = subprocess.check_output(
        [binary, "sequence", bank, *phrases], text=True
    ).splitlines()
    novel = set()
    for phrase, row in zip(phrases, lines, strict=True):
        count, supported, triples = re.fullmatch(
            r"(\d+) words, pairs supported (true|false), triples (\[.*\]), last pair endings \d+",
            row,
        ).groups()
        counts = ast.literal_eval(triples)
        assert int(count) == len(phrase.split()) == len(counts) + 2
        if supported == "true" and 0 in counts:
            novel.add(phrase)
    print("turns", len(turns), "eligible", sum(map(bool, turns)),
          "with unseen triple and all pairs supported twice",
          sum(bool(novel.intersection(turn)) for turn in turns))
    print("unique qualifying clauses", len(novel), "of", len(phrases))


if __name__ == "__main__":
    main(*sys.argv[1:])
