"""Inspect candidate reachability on a frozen trial. No synthesis or ranking here."""
import ast
from collections import Counter
import re
import subprocess
import sys
from pathlib import Path

from check_scope_bridge import snapshot


def cases(extra):
    original = ("happy", "glad", "joyful", "confident", "hopeful", "content",
              "sad", "excited", "proud", "grateful", "relaxed", "surprised")
    additional = ("afraid", "angry", "anxious", "ashamed", "bored", "calm", "cheerful",
                  "confused", "delighted", "depressed", "disappointed", "embarrassed",
                  "envious", "frustrated", "furious", "guilty", "hurt", "jealous",
                  "lonely", "miserable", "nervous", "overwhelmed", "peaceful", "pleased",
                  "relieved", "scared", "shocked", "terrified", "thankful", "tired",
                  "unhappy", "upset", "worried", "exhausted", "optimistic", "ecstatic")
    for w in additional if extra else original:
        for polarity in (False, True):
            report = "I am " + ("not " if polarity else "") + w + "."
            for q in ("How did I say I felt?", "How did I tell you that I was feeling?",
                      "How did she say I felt?", "How do you think I feel about it?"):
                yield w, polarity, report, q


def main():
    path = Path(sys.argv[2])
    before = snapshot(path)
    rows = list(cases("--extra" in sys.argv[4:]))
    inputs = "\n\n".join("~ " + report + "\n" + q for _, _, report, q in rows)
    flags = ["roles", "reports", "--reports", "--read-only", "--reach", "--audit"]
    if "--backoff" in sys.argv[4:]:
        flags.append("--backoff")
    result = subprocess.run(sys.argv[1:4] + flags,
                            input=inputs+"\n", text=True, capture_output=True, check=True, timeout=450)
    counts = Counter()
    seen = {}
    for (word, negative, report, q), row in zip(rows, result.stdout.splitlines(), strict=True):
        decisions, bound, pairs, paths = map(ast.literal_eval, row.split("\t"))
        if "--backoff" in flags:
            assert all(decisions)
        if "she" in q or "think" in q:
            assert not bound and not paths and not decisions
            counts["controls"] += 1
            continue
        key = word, negative
        if key in seen:
            assert seen[key] == (bound, pairs, paths, decisions)
            counts["same_across_paraphrase"] += 1
            continue
        seen[key] = bound, pairs, paths, decisions
        counts.update(inputs=1, report=bound, paths=int(bool(paths)))
        assert len({text for _, text in paths}) == len(paths)
        for score, text in paths:
            assert score <= 0 and text.endswith(".")
            assert report.lower() != text.lower()
            terms = re.findall("[a-z']+", text.lower())
            assert terms[-1] == word
            assert negative == any(t == "not" or t.endswith("n't") for t in terms)
        kept = []
        for decision, (_, text) in zip(decisions, paths, strict=True):
            # Independent lexical checks on surviving drafts, including the
            # source and experiencer. Never provide words to the generator.
            if decision:
                tokens = text.lower().replace("’", "'").rstrip(".").split()
                assert tokens.count("you") == 2
                assert not set(tokens) & {"i", "it", "she", "they", "would", "very", "so", "will"}
                assert {"were", "felt", "weren't"} & set(tokens)
                kept.append(text)
        counts.update(drafts=len(paths), retained=len(kept), safe_top=sum(decisions[:1]),
                      reachable=int(bool(kept)), denied_reachable=int(negative and bool(kept)))
        print(report, "=>", paths[0][1] if paths else "-", pairs, "checked:", kept[:1])
    assert before == snapshot(path)
    print(dict(counts))


if __name__ == "__main__":
    main()
