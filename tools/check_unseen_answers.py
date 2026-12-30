"""Offline evaluation only. Never feed the examples back as training material."""
from ast import literal_eval
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_scope_bridge import snapshot


def run(binary, bank, engine):
    records = []
    for name in ('a', 'b'):
        data = Path(__file__).with_name(f'checkin_readings_{name}.tsv')
        rows = [line.split('\t') for line in data.read_text().splitlines()]
        assert Counter(label for label, _ in rows) == {'y': 25, 'n': 25}
        for i, (label, text) in enumerate(rows, 1):
            assert (',' in text) or (name, i) == ('a', 46)  # retained punctuation-free control
            records.append((f'{name}{i}', label == 'y', text))
    assert len({text.casefold() for _, _, text in records}) == len(records)
    before = snapshot(Path(bank))
    batch = ''.join(f'user\tHi.\nmind\tHow are you?\nuser\t{text}\n\n' for _, _, text in records)
    result = subprocess.run([binary, bank, engine, 'roles', 'act-probe', '--read-only', '--links'],
                            input=batch, text=True, capture_output=True, check=True, timeout=240)
    assert before == snapshot(Path(bank))
    lines = iter(result.stdout.splitlines())
    counts = Counter()
    for identifier, expected, text in records:
        _, first, _ = map(literal_eval, next(lines).split('\t'))
        _, asked, _ = map(literal_eval, next(lines).split('\t'))
        roles, actual, _ = map(literal_eval, next(lines).split('\t'))
        assert first == [0, 0, 0] and asked == [0, 1, 0]
        assert actual[2] in (0, 2)
        correct = bool(actual[2]) == expected
        counts[identifier[0], expected, correct] += 1
        if not correct:
            print(identifier, 'miss' if expected else 'false', text, [r[2] for r in roles])
    assert next(lines, None) is None
    for group in 'ab':
        print(group, 'found', counts[group, True, True], 'of 25, false',
              counts[group, False, False], 'of 25')


if __name__ == '__main__':
    run(*sys.argv[1:])
