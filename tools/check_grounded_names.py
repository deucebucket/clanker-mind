"""Compare actual conversation trajectories. Never pass answer keys to the mind."""
import ast
from collections import Counter, defaultdict
import os
from pathlib import Path
import subprocess
import sys

from check_meaning_transfer import words
from check_scope_bridge import snapshot

ROOT = Path(__file__).parent


def panels(panel):
    if panel != "old":
        filename = {"fresh": "naming_first.tsv", "revised": "naming_fresh.tsv", "sealed": "naming_final.tsv"}[panel]
        data = (ROOT / filename).read_text().splitlines()
        for line in data:
            term, first, near, far, misleading, unrelated = line.split("\t")
            yield term, first, [near, far, misleading, unrelated]
    else:
        definitions = {term: first for term, _, first, *_ in (
            row.split("\t") for row in (ROOT / "meaning_reuse.tsv").read_text().splitlines())}
        for line in (ROOT / "meaning_reverse.tsv").read_text().splitlines():
            term, near, far, other = line.split("\t")
            yield term, definitions[term], [near, far, other]


def run(binary, bank, engine, panel, mode):
    terms = {}
    questions = []
    feed = []
    for i, (term, first, prompts) in enumerate(panels(panel), 1):
        assert term not in terms and term in words(first)
        terms[term] = i
        feed += [first, f"@review\t{term}\t{i}\t1\ttrue"]
        for kind, q in zip(("near", "far", "control", "unrelated"), prompts):
            assert q.endswith("?") and term not in words(q)
            questions.append((term, kind, q))
    assert len(terms) == 24 and len(questions) == (72 if panel == "old" else 96)
    if mode in ("withdraw","retired"):
        feed.extend(f"@review\t{term}\t{i}\t2\tfalse" for term, i in terms.items())
    feed.extend(q for _, _, q in questions)
    before = snapshot(Path(bank))
    assert before
    flags = {"base": [], "ground": ["--ground-names"], "withdraw": ["--ground-names"],
             "direction": ["--check-direction"], "slot": ["--name-slot"], "retired": ["--name-slot"]}[mode]
    result = subprocess.run([binary, bank, engine, "roles", "volatile-baseline",
                             "--review-terms", "--naming-trace", *flags],
                            env=dict(os.environ, CLANKER_NAMING_CONTRASTS=str(ROOT/"naming_contrasts.tsv")),
                            input="\n".join(feed)+"\n", text=True, capture_output=True, timeout=1800)
    assert result.returncode == 0, result.stderr[-500:]
    assert snapshot(Path(bank)) == before
    receipts = [line=="reviewed true" for line in result.stderr.splitlines()
                if line.startswith("reviewed ")]
    approved = {term for term, ok in zip(terms, receipts[:len(terms)], strict=True) if ok}
    if mode in ("withdraw","retired"):
        assert receipts[len(terms):] == receipts[:len(terms)]
    print("reviewed", len(approved), "skipped", sorted(terms.keys()-approved), flush=True)
    assert len(receipts) == (48 if mode in ("withdraw","retired") else 24)
    lines = result.stdout.splitlines()
    assert len(lines) == len(questions)+len(terms)
    counts = defaultdict(Counter)
    inputs = {first for _, first, _ in panels(panel)}
    for i, ((term, kind, q), line) in enumerate(zip(questions, lines[len(terms):], strict=True)):
        name, source, n, said, pool, filled = map(ast.literal_eval, line.split("\t"))
        assert not said or said in pool
        if name:
            assert name in approved and mode not in ("withdraw","retired") and terms[name] == source and n >= 2
            assert name in pool or filled
        expected = term if kind in ("near", "far") else None
        inputs.add(q)
        emitted = words(said) & terms.keys()
        counts[kind].update(rows=1, right=name==expected, wrong=bool(name and name!=expected),
                            exact=bool(expected and said.lower()==expected),
                            stray=bool(emitted-{expected}), copied=said in inputs)
        if name or emitted:
            print(i, kind, source, n, name==expected, said==name, repr(said))
    for kind, values in counts.items():
        print(mode, kind, dict(values), flush=True)


if __name__ == "__main__":
    run(*sys.argv[1:4], sys.argv[4], sys.argv[5])
