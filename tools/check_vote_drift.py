"""Single controlled lesson, then two opposite votes on a disposable mind.

Keep the answer pair fixed across opposite and unrelated questions. Positive
means the spice answer gained relative to the mild answer in every group.
No reply is generated. No held question or answer is saved by the experiment.
"""
from collections import defaultdict
from pathlib import Path
import statistics
import subprocess
import sys


def cases():
    yield "lesson", "I like spicy food.", "You like spicy food.", "You like mild food."
    for dish in ("soup", "bread", "rice", "noodles", "chicken", "sauce", "pizza", "beans"):
        for prompt, label in (
            ("I like spicy {}.", "related"),
            ("I like mild {}.", "opposite"),
            ("I do not like spicy {}.", "denial"),
            ("My neighbor likes spicy {}.", "other person"),
            ("My neighbor prefers mild {}.", "other preference"),
            ("She said she prefers mild {}.", "reported preference"),
            ("I cooked {} yesterday.", "neutral"),
            ("How long does it take to cook {}?", "duration"),
        ):
            yield label, prompt.format(dish), f"You like spicy {dish}.", f"You like mild {dish}."
        for item in ("books", "music", "cars", "winter"):
            yield "unrelated", f"I like {item} more than {dish}.", "You like music.", "You like books."


def main(exe, bank):
    rows = list(cases())
    data = "".join("\t".join(row[1:])+"\n" for row in rows)
    result = subprocess.run([exe, bank], input=data, text=True, capture_output=True,
                            check=True, timeout=180)
    scores = defaultdict(list)
    seen = set()
    for line in result.stdout.splitlines():
        step, index, a, b = line.split()
        key = int(step), int(index)
        assert key not in seen
        seen.add(key)
        scores[int(step), rows[int(index)][0]].append(float(a)+float(b))
    assert seen == {(s, i) for s in range(3) for i in range(len(rows))}
    for (step, label), values in scores.items():
        print(bank.name, step, label, len(values), "gain", sum(v>0 for v in values),
              "loss", sum(v<0 for v in values), "mean", round(statistics.mean(values), 6))


if __name__ == "__main__":
    main(*map(Path, sys.argv[1:]))
