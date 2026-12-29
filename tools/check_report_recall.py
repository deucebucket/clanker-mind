"""Separate typed retrieval, unsigned word pull, ranked wording and semantic failures."""
from collections import Counter
import ast
import re
import subprocess
import sys

from check_scope_bridge import snapshot, Path


EMPTY = ("", 0, 0)


def cases():
    for word in ("happy", "glad", "joyful", "confident", "hopeful", "content"):
        for neg in (0, 1):
            target = (word, neg, 1)
            report = "I am " + ("not " if neg else "") + word + "."
            q = "How did I say I felt?"
            yield "recall", [report, "The post arrived before noon."], q, target
            yield "event", [report, "I finally finished repairing the tank."], "How do you think I feel about it?", EMPTY
            for question in ("How did I tell you that I was feeling?", "How did I mention I felt?",
                             "How did I report that I felt?", "How did I say I was feeling?"):
                yield "paraphrase", [report], question, target
            for question in ("How did she say I felt?", "How did I say you felt?", "How did I say I felt about it?",
                             "How do I feel?", "Why did I say I felt that way?", "How did I say I felt"):
                yield "scope", [report], question, EMPTY
            for other in ("You are happy.", "Alex is sad.", "I doubt he saw the bicycle.",
                          "My neighbor said he was sad."):
                yield "other", [report, other], q, target
            for other in ("I doubt it happened.", "I am unsure if that was true.",
                          "I am not sure whether it was accurate.", "I am very", "I am undecided about that."):
                yield "abstain", [report, other], q, EMPTY
            yield "remote", [report] + ["The weather changed."] * 37, q, target
            yield "replacement", [report, "I feel sad."], q, ("sad", 0, 2)
            yield "empty", [], q, EMPTY


def run(rows, enabled, read_only):
    mode = (["--reports"] if enabled else []) + (["--read-only"] if read_only else [])
    script = "\n\n".join("\n".join(["~ " + x for x in hist] + [q]) for _, hist, q, _ in rows)
    cmd = sys.argv[1:] + ["roles", "reports", "--scoped"] + mode
    trial = subprocess.run(cmd, input=script + "\n", check=True, capture_output=True,
                           text=True, timeout=600)
    return [tuple(map(ast.literal_eval, line.split("\t"))) for line in trial.stdout.splitlines()]


def main():
    path = Path(sys.argv[2])
    hashes = snapshot(path)
    rows = list(cases())
    stats = Counter()
    for (kind, _, _, target), (report, _, _) in zip(rows, run(rows, True, True), strict=True):
        stats[kind] += 1
        assert report == target, (kind, report, target)
    print("evidence", stats, sum(stats.values()), flush=True)
    probe = [r for r in rows if r[0] in ("recall", "event", "paraphrase", "replacement")]
    base = run(probe, False, False)
    trial = run(probe, True, False)
    counts = Counter()
    for (kind, _, q, target), (empty, old, first), (report, said, pool) in zip(probe, base, trial, strict=True):
        assert empty == EMPTY and report == target
        word, neg, _ = target
        if not word or neg:
            assert (old, first) == (said, pool)
            continue
        mentions = lambda t: word in re.findall("[a-z]+", t.lower())
        counts.update(n=1, before=int(any(map(mentions, first))), after=int(any(map(mentions, pool))),
                      draft_change=int(first != pool), winner_change=int(old != said),
                      mentions=int(mentions(said)), echoed=int(said.lower() == q.lower()))
        if any(map(mentions, pool)):
            print(kind, word, [t for t in pool if mentions(t)][:2], "won", said)
    print("positive", dict(counts), "unchanged controls", len(probe)-counts["n"])
    assert snapshot(path) == hashes
    print("unchanged", sorted(hashes))


if __name__ == "__main__":
    main()
