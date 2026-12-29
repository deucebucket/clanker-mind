"""Inspect candidate reachability on a frozen trial. No synthesis or ranking here."""
import ast
from collections import Counter
import re
import subprocess
import sys
from pathlib import Path

from check_scope_bridge import snapshot


def cases():
    for w in ("happy", "glad", "joyful", "confident", "hopeful", "content",
              "sad", "excited", "proud", "grateful", "relaxed", "surprised"):
        for polarity in (False, True):
            report = "I am " + ("not " if polarity else "") + w + "."
            for q in ("How did I say I felt?", "How did I tell you that I was feeling?",
                      "How did she say I felt?", "How do you think I feel about it?"):
                yield w, polarity, report, q


def main():
    path = Path(sys.argv[2])
    before = snapshot(path)
    rows = list(cases())
    inputs = "\n\n".join("~ " + report + "\n" + q for _, _, report, q in rows)
    result = subprocess.run(sys.argv[1:] + ["roles", "reports", "--reports", "--read-only", "--reach"],
                            input=inputs+"\n", text=True, capture_output=True, check=True, timeout=450)
    counts = Counter()
    seen = {}
    for (word, negative, report, q), row in zip(rows, result.stdout.splitlines(), strict=True):
        bound, pairs, paths = map(ast.literal_eval, row.split("\t"))
        if "she" in q or "think" in q:
            assert not bound and not paths
            counts["controls"] += 1
            continue
        key = word, negative
        if key in seen:
            assert seen[key] == (bound, pairs, paths)
            counts["same_across_paraphrase"] += 1
            continue
        seen[key] = bound, pairs, paths
        counts.update(inputs=1, report=bound, paths=int(bool(paths)))
        assert len({text for _, text in paths}) == len(paths)
        for score, text in paths:
            assert score <= 0 and text.endswith(".")
            assert report.lower() != text.lower()
            terms = re.findall("[a-z']+", text.lower())
            assert terms[-1] == word
            assert negative == any(t == "not" or t.endswith("n't") for t in terms)
        if paths:
            print(report, "=>", paths[0][1], pairs)
        else:
            print(report, "no path", "bound", bound)
    assert before == snapshot(path)
    print(dict(counts))


if __name__ == "__main__":
    main()
