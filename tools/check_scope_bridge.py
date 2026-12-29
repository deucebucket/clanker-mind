"""Paired synthetic trials through Rust and the frozen V8 reader on disposable weights."""
import ast
from collections import Counter, defaultdict
import hashlib
import re
from pathlib import Path
import subprocess
import sys

from check_perspective_scope import cases


def probes():
    for group, sentence in cases():
        yield group if group in {"self", "intensified"} else "protected", [sentence]
    for word in ("happy", "delighted", "glad", "joyful", "content", "confident",
                 "eager", "optimistic", "hopeful", "fortunate", "successful", "pleased"):
        for prefix in ("I feel", "I'm", "I’m really", "I AM SO"):
            yield "variant", [f"{prefix} {word}!"]
        for sentence in (
            f"I am {word}?", f"I am {word}", f"I am {word}...",
            f"I am {word}, apparently.", f"I am {word} for you.",
            f"I am hardly {word}.", f"I'm not {word}.", f"I am never {word}.",
            f"She said, “I am {word}.”", f"“I am {word}.”",
            f"I am {word}. She is not.", f"If I am {word}, I will stay.",
            f"I am {word} but she is upset.", f"They are {word}!",
            f"You are so {word}.", f"I wanted you to feel {word}.",
        ):
            yield "protected", [sentence]
    for noun in ("love", "trust", "win", "help"):
        yield "protected", [f"I am {noun}."]


def conversations():
    for word in ("happy", "glad", "joyful", "confident", "hopeful", "content"):
        for first in [f"I am {word}.", f"I am not {word}."]:
            yield "recall", [first, "The post arrived before noon.", "How did I say I felt?"]
            yield "dialogue", [first, "I finally finished repairing the tank.",
                               "How do you think I feel about it?"]


def snapshot(path):
    hashes = {}
    for ext in (".words", ".mind", ".fresh"):
        p = path.with_suffix(ext)
        if p.exists():
            with p.open("rb") as stream:
                hashes[ext] = hashlib.file_digest(stream, "sha256").digest()
    return hashes


def compare(rows, read_only):
    turns = "\n\n".join("\n".join(history) for _, history in rows) + "\n"
    cmd = sys.argv[1:] + ["roles", "perspective"] + (["--read-only"] if read_only else [])

    def trial(flags):
        result = subprocess.run(cmd + flags, input=turns, text=True, check=True,
                                capture_output=True, timeout=600)
        print(result.stderr.strip())
        return [tuple(map(ast.literal_eval, row.split("\t"))) for row in result.stdout.splitlines()]

    base, scoped = trial([]), trial(["--scoped"])
    groups = defaultdict(Counter)
    expected = [(kind, history, i) for kind, history in rows for i in range(len(history))]
    paired = {}
    for (kind, history, i), old, new in zip(expected, base, scoped, strict=True):
        text = history[i]
        assert old[0] == new[0], (text, old, new)
        if kind == "protected":
            assert old == new, (text, old, new)
        if i:
            assert old[1] == new[1]
        if old[1] != new[1]:
            assert new[1][0] > old[1][0], (text, old, new)
        if text == "I am happy." and read_only and sys.argv[2].endswith("base.words"):
            assert (old[1][0], new[1][0]) == (103, 164)
        groups[(kind, i)].update(n=1, landed=int(old[1] != new[1]), own=int(old[2] != new[2]),
                                 below=int(old[1][0] < 128), crossed=int(old[1][0] < 128 < new[1][0]),
                                 winner=int(old[3] != new[3]), draft_scores_changed=int(old[4] != new[4]),
                                 empty=int(not new[3]), echoed=int(text.lower() == new[3].lower()))
        if not read_only:
            if i == 2:
                word = history[0].split()[-1].strip(".")
                keys = [set(re.findall("[a-z]+", t.lower())) for t, _ in new[4]]
                groups[(kind, i)].update(
                    anchor=int(any(word in words for words in keys)),
                    negated_anchor=int(any({word, "not"} <= words for words in keys)),
                    winner_anchor=int(word in re.findall("[a-z]+", new[3].lower())),
                )
                if (kind, word) in paired:
                    prior = paired[kind, word]
                    groups[(kind, i)].update(pairs=1, same_winner=int(prior[3] == new[3]),
                                             same_pool=int(prior[4] == new[4]))
                else:
                    paired[kind, word] = new
            print(text, "=>", new[3])
    for key, values in groups.items():
        print(key, dict(values), flush=True)


if __name__ == "__main__":
    path = Path(sys.argv[2])
    before = snapshot(path)
    compare(list(probes()), True)
    compare(list(conversations()), False)
    assert snapshot(path) == before
    print("unchanged", sorted(before))
