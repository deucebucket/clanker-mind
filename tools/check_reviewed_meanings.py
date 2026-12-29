"""Compare ordinary local updates and a single explicit term review, offline."""
import ast
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import sys

from check_meaning_transfer import words
from check_scope_bridge import snapshot


def cases():
    seen = set()
    for line in Path(__file__).with_name("meaning_reuse.tsv").read_text().splitlines():
        term, pair, first, detour, definition, usage, other = line.split("\t")
        markers = {w.strip() for w in pair.split(",")}
        assert term not in seen and term.isalpha() and term.islower()
        assert len(markers) == 2 and markers <= words(first)
        assert term in words(first) & words(definition) & words(usage)
        assert term not in words(detour + " " + other)
        assert all(q.endswith("?") for q in [definition, usage, other])
        seen.add(term)
        for kind, q in zip(("define", "apply", "other"), (definition, usage, other)):
            yield kind, term, markers, (first, detour, q)
    assert len(seen) == 24


def main(binary, bank, engine):
    rows = list(cases())
    groups = []
    for _, term, _, (first, second, q) in rows:
        for approved in (False, True):
            review = f"@review\t{term}\t1\t1\ttrue\n" if approved else ""
            groups.append(first + "\n" + review + second + "\n" + q)
    before = snapshot(Path(bank))
    assert before
    out = subprocess.run([binary, bank, engine, "roles", "volatile-baseline",
                          "--meaning-trace", "--review-terms"],
                         input="\n\n".join(groups)+"\n", text=True, capture_output=True,
                         timeout=1800, check=True, env=dict(os.environ, CLANKER_SEARCH_STAGES="1"))
    assert snapshot(Path(bank)) == before
    lines = iter(out.stdout.splitlines())
    stderr = out.stderr.split("end-meaning-turn")
    assert len(stderr) == 6*len(rows)+1
    reviews = iter(line for line in out.stderr.splitlines() if line.startswith("reviewed "))
    totals = {}
    for i, (kind, term, markers, turns) in enumerate(rows):
        accepted = next(reviews) == "reviewed true"
        for arm in range(2):
            triple = [next(lines) for _ in turns]
            if not arm:
                baseline = triple
            assert triple[:2] == baseline[:2], (i, "premature change")
            if kind == "other" or not accepted:
                assert triple == baseline, (i, "unrelated change")
            _, _, said, pool, filled = map(ast.literal_eval, triple[-1].split("\t"))
            assert not said or said in pool
            evidence = [dict(ast.literal_eval(line[9:]))
                        for line in stderr[6*i+3*arm+2].splitlines() if line.startswith("evidence ")]
            assert len(evidence) == 1 - filled
            stages = [evidence[0].get(w, 0) for w in markers] if evidence else []
            hits = [draft for draft in pool if words(draft) & markers]
            result = totals.setdefault((kind, arm), Counter())
            result.update(rows=1, eligible=accepted, direct=filled, drafts=len(pool),
                          picked=any(n & 8 for n in stages), pool_any=bool(hits),
                          pool_both=any(markers <= words(d) for d in hits),
                          winner_any=bool(markers & words(said)), winner_both=markers <= words(said),
                          copied=said in turns, changed=said != ast.literal_eval(baseline[-1].split("\t")[2]))
            print(json.dumps([i, kind, arm, accepted, said, hits]))
    assert next(lines, None) is None and next(reviews, None) is None
    for key, data in totals.items():
        print(*key, dict(data))


if __name__ == "__main__":
    main(*sys.argv[1:])
