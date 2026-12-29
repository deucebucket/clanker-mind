"""Retrieve reviewed terms without their names, then test actual selection."""
import ast
from collections import Counter
import os
from itertools import combinations
import math
import struct
from pathlib import Path
import subprocess
import sys

from check_meaning_transfer import words
from check_scope_bridge import snapshot


# Inspired by Josué Iñaki Pico's Demiurge answer trace and matched removal
# tests (https://github.com/Aero-by-AI/demiurge/tree/5c1f6b55923ea93fe4d41049795a43280abffebb/answer_trace).
# Here we isolate only the final arithmetic on a fixed set of drafts.
# No code, model, or training data from Demiurge is used.
def score(row, omitted):
    values = [0.0 if label in omitted else value for label, value in row]
    total = values[0]
    for value in values[1:]:
        total += value
    assert math.isfinite(total)
    return total


def replay(scores, pool, said, name, term, stats):
    if not scores:
        assert not said and not pool
        return
    labels = tuple(label for label, _ in scores[0][1])
    assert len(set(labels)) == len(labels) == 14 and len(scores) == len(pool)
    for total, row in scores:
        assert tuple(k for k, _ in row) == labels
        assert struct.pack(">d", score(row, ())) == struct.pack(">d", total)
    def best(omitted):
        def key(i):
            value = score(scores[i][1], omitted)
            return value, math.copysign(1.0, value), i
        return max(range(len(scores)), key=key)
    original = best(())
    assert pool[original] == said
    for size in (1, 2):
        for removed in combinations(labels, size):
            changed = best(removed)
            stats[removed].update(cases=1, flips=changed != original,
                                  recovered=bool(name == term == pool[changed] and said != term),
                                  lost=said == term and pool[changed] != term,
                                  false=bool(name and name != term and pool[changed] == name))


def main(binary, bank, engine, *flags):
    audit = "--audit" in flags
    from collections import defaultdict
    effects = defaultdict(Counter)
    root = Path(__file__).parent
    lessons = {}
    for line in (root/"meaning_reuse.tsv").read_text().splitlines():
        term, _, first, *_ = line.split("\t")
        lessons[term] = first
    questions = []
    for line in (root/"meaning_reverse.tsv").read_text().splitlines():
        term, clues, paraphrase, other = line.split("\t")
        for label, q in zip(("clues", "paraphrase", "other"), (clues, paraphrase, other)):
            assert term in lessons and not words(q).intersection(lessons)
            questions.append((term, label, q))
    assert len(lessons) == 24 and Counter(t for t, _, _ in questions) == Counter(dict.fromkeys(lessons, 3))
    before = snapshot(Path(bank))
    assert before
    for mode in ("untrained", "unreviewed", "both", "withdrawn"):
        if audit and mode != "both":
            continue
        feed = []
        source = {}
        for i, (term, first) in enumerate(lessons.items(), 1):
            source[term] = i
            feed.append(first)
            if mode != "unreviewed":
                feed.append(f"@review\t{term}\t{i}\t1\ttrue")
        if mode == "withdrawn":
            feed.extend(f"@review\t{term}\t{i}\t2\tfalse" for term, i in source.items())
        feed.extend(q for _, _, q in questions)
        env = os.environ.copy()
        env.pop("CLANKER_NAMING_CONTRASTS", None)
        if mode != "untrained":
            env["CLANKER_NAMING_CONTRASTS"] = str(root/"naming_contrasts.tsv")
        result = subprocess.run([binary, bank, engine, "roles", "volatile-baseline",
                                 "--review-terms", "--naming-trace", *(["--score-trace"] if audit else [])], env=env,
                                input="\n".join(feed)+"\n", text=True,
                                capture_output=True, timeout=1200)
        assert result.returncode == 0, result.stderr[-500:]
        assert before == snapshot(Path(bank))
        assert "reviewed false" not in result.stderr
        assert result.stderr.count("reviewed true") == len(feed)-len(lessons)-len(questions)
        lines = result.stdout.splitlines()
        assert len(lines) == len(lessons) + len(questions)
        stats = {}
        for (term, label, _), line in zip(questions, lines[len(lessons):], strict=True):
            name, turn, n, *extra, said, pool, filled = map(ast.literal_eval, line.split("\t"))
            if audit:
                assert "role-mask " not in result.stderr and not filled
                replay(extra[0], pool, said, name, term if label != "other" else "", effects)
            if name:
                assert name in source and turn == source[name] and n >= 2
                assert mode == "both"
            assert said in pool or not said
            stats.setdefault(label, Counter()).update(
                rows=1, matched=name==term, wrong=bool(name and name!=term),
                proposed=bool(name and name in pool), named=said.lower()==term,
                any_label=bool(words(said).intersection(lessons)), lookup=filled)
        for label, count in stats.items():
            print(mode, label, dict(count), flush=True)


    if audit:
        assert len(effects) == 105
        for keys, counts in effects.items():
            print("+".join(keys), dict(counts))


if __name__ == "__main__":
    main(*sys.argv[1:])
