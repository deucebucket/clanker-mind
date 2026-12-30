"""Measure missing answer candidates separately from lost competition (#50, #203)."""
from ast import literal_eval
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_scope_bridge import snapshot
from check_answer_replay import histories, comma_histories


def run(binary, bank, engine):
    before = snapshot(Path(bank))

    def probe(mode, batch, *flags):
        p = subprocess.run([binary, bank, engine, 'roles', mode, *flags], input=batch, text=True,
                           capture_output=True, check=True, timeout=1200)
        assert before == snapshot(Path(bank))
        return iter(p.stdout.splitlines())

    rows = list(comma_histories()) + [r for r in histories() if r[0]=='state']
    assert len(rows) == len({tuple(t) for _, t in rows}) == 72
    batch = ''.join('\n'.join(turns) + '\n\n' for _, turns in rows)
    lines = probe('answer-trial', batch, '--answer-parts')
    tests = []
    for _, turns in rows:
        next(lines)
        next(lines)
        said, pool, sources = map(literal_eval, next(lines).split('\t'))
        assert said == max(reversed(pool), key=lambda d: d[1], default=('',))[0]
        assert all(len(ts) == 14 and abs(sum(n for _, n in ts)-s) < 1e-7 for _, s, ts in pool)
        tests.append((turns[-1], said, pool, bool(sources[0])))
    assert next(lines, None) is None
    questions = {t for t, *_ in tests}
    # A draft can answer a state request while remaining otherwise poor.
    inputs = sorted({(q, d[0]) for q, _, pool, _ in tests for d in pool})
    batch = ''.join(f'user\t{q}\nmind\t{draft}\n\n' for q, draft in inputs)
    lines = probe('act-probe', batch, '--read-only')
    settles = set()
    for pair in inputs:
        assert literal_eval(next(lines).split('\t')[1])[0] == 1
        if not literal_eval(next(lines).split('\t')[1])[0]:
            settles.add(pair)
    assert next(lines, None) is None
    print(len(questions), 'final prompts,', len(inputs), 'distinct question/draft pairs')
    for label, group in [('commas', tests[:48]), ('earlier', tests[48:])]:
        stats, wins, runners = Counter(), Counter(), Counter()
        for q, said, pool, pending in group:
            valid = [(s, text) for text, s, _ in pool if (q, text) in settles]
            stats.update(turns=1, pool=len(pool), available=bool(valid), won=(q, said) in settles,
                         pending=pending, missing=not valid, lost=bool(valid) and (q, said) not in settles)
            wins[said] += 1
            if valid and (q, said) not in settles:
                runners[max(valid)[1]] += 1
        print(label, dict(stats))
        print('winners', wins.most_common(4), 'lost', runners.most_common(5))


if __name__ == '__main__':
    run(*sys.argv[1:])
