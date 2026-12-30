"""Re-score identical pools, changing only whose older words count as topics."""
from ast import literal_eval
from collections import Counter
from pathlib import Path
import subprocess
import sys
from check_scope_bridge import snapshot


def histories():
    for noun, work, extra in [
        ('garden', 'planting seeds', 'the tomatoes'),
        ('bike', 'repairing the engine', 'the brakes'),
        ('kitchen', 'making bread', 'the oven'),
        ('class', 'teaching music', 'the piano'),
        ('boat', 'painting the deck', 'the sails'),
        ('garage', 'sorting tools', 'the workbench'),
        ('book', 'writing a story', 'the ending'),
        ('dog', 'training a puppy', 'the leash'),
    ]:
        first = [f"I'm working on my {noun}.", f"I spent all morning {work}.",
                 "It's rewarding and frustrating at the same time."]
        for kind, tail in [
            ('contrast', ["It can be, but it's one of the best things I've done.",
                          "What do you think I like about it?"]),
            ('continue', [f"I still need to check {extra}.", "What should I do next?"]),
            ('switch', ["On another subject, do you prefer tea or coffee?", "How do you take your coffee?"]),
            ('return', ["Anyway, do you like jazz?", f"Back to my {noun}, what was I working on?"]),
        ]:
            yield kind, first + tail


def run(binary, bank, engine):
    rows = list(histories())
    assert len(rows) == len({tuple(t) for _, t in rows}) == 32
    before = snapshot(Path(bank))
    batch = ''.join('\n'.join(turns) + '\n\n' for _, turns in rows)
    p = subprocess.run([binary, bank, engine, 'roles', 'topic-trial'], input=batch,
                       text=True, capture_output=True, check=True, timeout=1200)
    assert before == snapshot(Path(bank))
    lines = iter(p.stdout.splitlines())
    stats = {k: Counter() for k in ('first', 'shared', 'contrast', 'continue', 'switch', 'return')}
    for kind, turns in rows:
        for i, text in enumerate(turns):
            said, pool, both, visitor, current = map(literal_eval, next(lines).split('\t'))
            if i == 0:
                assert both == visitor == current
            for _, scores, terms in pool:
                assert len(terms) == 14 and abs(sum(x for _, x in terms)-scores[0]) < 1e-7
                if i == 0:
                    assert len(set(scores)) == 1
            winners = [max(reversed(pool), key=lambda d:d[1][col], default=('',))[0] for col in range(3)]
            assert said == winners[0]
            # Count the identical prefix only once per subject.
            if i < 3 and kind != 'contrast':
                continue
            group = 'first' if not i else 'shared' if i < 3 else kind
            c = stats[group]
            c.update(turns=1, active=len(both), own_only=len(dict(both).keys()-dict(visitor).keys()),
                     visitor=len(visitor), current=len(current), drafts=len(pool),
                     own_changed=sum(a!=b for _, (a,b,_), _ in pool),
                     own_winner=said!=winners[1], current_winner=said!=winners[2],
                     old_visitor=winners[1]!=winners[2])
            if len(set(winners)) > 1:
                print('change', group, text, winners)
    assert next(lines, None) is None
    for group, counts in stats.items():
        print(group, dict(counts))
    print('total', dict(sum(stats.values(), Counter())))


if __name__ == '__main__':
    run(*sys.argv[1:])
