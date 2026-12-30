"""Projection only. Do not infer what the judge delivered from this check."""
import ast
from collections import Counter, defaultdict
import os
from pathlib import Path
import subprocess
import sys

from check_name_direction import probes
from check_scope_bridge import snapshot


def cases():
    for group, swapped, term, (first, review, question) in probes():
        if group == "symmetric":
            continue
        prefix, desc = first.split(" means a ")
        q_start, asked = question.split(" call a ")
        for pattern, left, right in (
            ("plain", "", ""),
            ("modified", "small ", "small "),
            ("added", "", "small "),
            ("omitted", "small ", ""),
        ):
            yield group, swapped, pattern, term, (
                prefix+" means a "+left+desc, review, q_start+" call a "+right+asked)


def main(binary, bank, engine):
    rows = list(cases())
    data = "\n\n".join("\n".join(turns) for *_, turns in rows)
    before = snapshot(Path(bank))
    assert before
    path = Path(__file__).with_name("naming_contrasts.tsv")
    result = subprocess.run([binary, bank, engine, "roles", "volatile-baseline", "--read-only",
                             "--review-terms", "--naming-trace", "--check-direction"],
                            input=data+"\n", text=True, capture_output=True, check=True,
                            env=dict(os.environ, CLANKER_NAMING_CONTRASTS=str(path)), timeout=900)
    assert snapshot(Path(bank)) == before
    assert result.stderr.count("reviewed true") == len(rows)
    output = result.stdout.splitlines()
    assert len(output) == 2*len(rows)
    groups = defaultdict(Counter)
    for (group, swapped, pattern, label, _), line in zip(rows, output[1::2], strict=True):
        name, source, n, said, pool, filled = map(ast.literal_eval, line.split("\t"))
        if name:
            assert name == label and source == 1 and n >= 2
        assert not said and not pool and not filled
        groups[pattern, swapped].update(cases=1, suggested=bool(name))
    for key, counts in groups.items():
        print(*key, dict(counts))


if __name__ == "__main__":
    main(*sys.argv[1:])
