"""Isolate one structural penalty in the pinned reader. No weight changes."""
from collections import Counter
from pathlib import Path
import sys
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "clanker"))
from engine.pendulum import StructureDetector, VOCABULARY, compute_vadug


def cases():
    for state in ("happy", "glad", "pleased", "excited", "proud", "grateful",
                  "hopeful", "confident", "relieved", "thrilled", "calm", "joyful"):
        for form, subject in [("self", "I am"), ("addressed", "You are"),
                              ("third", "Alex is"), ("plural", "We are")]:
            yield form, f"{subject} {state}."
            yield form + "_negated", f"{subject} not {state}."
        yield "reported", f"Alex said I am {state}."
        yield "contrast", f"I am {state}, but you are not."
        yield "embedded", f"I hope you are {state}."
        yield "intensified", f"I am very {state}."
    for word in ("sad", "upset", "lonely", "angry", "afraid", "ashamed",
                 "miserable", "nervous", "worried", "hurt", "disappointed", "unhappy"):
        yield "negative", f"I am {word}."


def main():
    original = StructureDetector.detect_all

    def omit(self, roles):
        return [m for m in original(self, roles) if m.pattern != "DIRECTED_POSITIVE"]

    print("start", VOCABULARY.get("start"))
    for side in ("speaker", "listener"):
        rows = list(cases())
        baseline = [compute_vadug(t, perspective=side)[0] for _, t in rows]
        with patch.object(StructureDetector, "detect_all", omit):
            trial = [compute_vadug(t, perspective=side)[0] for _, t in rows]
        assert StructureDetector.detect_all is original
        group = {}
        for (kind, text), a, b in zip(rows, baseline, trial, strict=True):
            group.setdefault(kind, Counter()).update(n=1, changed=int(a != b),
                crossed=int(a.v < 128 < b.v), below=int(a.v < 128), above_after=int(b.v > 128))
            if kind == "self":
                print(side, text, a.v, b.v)
        for kind, counts in group.items():
            print(side, kind, *counts.values())


if __name__ == "__main__":
    main()
