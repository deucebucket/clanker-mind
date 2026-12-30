"""Independent families outside the original comma development grid (#204)."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys
from check_scope_bridge import snapshot


def cases():
    for adjective in ('good', 'fine', 'happy', 'sad', 'tired'):
        for prefix in ('I feel ', 'I’m feeling ', 'I am really ', 'I’m ', ''):
            report = prefix + adjective
            for suffix in (', or maybe not.', ', or so I thought.', ', or am I?',
                           ', nervous or scared?', ', at least I was yesterday.',
                           ', if I sleep.', ', unless it rains.', ', she said.',
                           ', he told them.', ', or so they say.'):
                yield 'uncertain', report + suffix, False
            for suffix in (', how about you?', ', but what about you?', ', and you?',
                           ', thanks for asking.', ', and the rain stopped.',
                           ', but my friend is sad.', ', even though work is hard.',
                           ', so I can help.', ', for now.', ', especially today.'):
                yield 'reported', report + suffix, True
            for suffix in (', and she said she was sad.', ', but if it rains I will stay home.',
                           ', but I asked if you were okay.', ', and I was late yesterday.',
                           ', I was at work.', ', but he told me.', ', she said she was fine.',
                           ', and my friend asked.', ', and I wonder if you are.',
                           ', but I was tired yesterday.'):
                yield 'separate clause', report + suffix, True
            for suffix in ('. Or are you?', '! If it rains, take cover.',
                           '. She said something.', '. My friend is not.', '. Or is he tired?'):
                yield 'new sentence', report + suffix, True


def run(binary, bank, engine, *flags):
    rows = list(cases())
    assert len(rows) == len(set(t for _, t, _ in rows)) == 875
    before = snapshot(Path(bank))
    batch = ''.join("user\tHello.\nmind\tHow are you?\nuser\t" + t + "\n\n" for _, t, _ in rows)
    p = subprocess.run([binary, bank, engine, "roles", "act-probe", "--read-only", "--links"],
                       input=batch, capture_output=True, text=True, check=True, timeout=240)
    assert before == snapshot(Path(bank))
    lines = iter(p.stdout.splitlines())
    total, errors = Counter(), Counter()
    for family, prompt, expected in rows:
        next(lines)
        next(lines)
        _, sources, _ = map(ast.literal_eval, next(lines).split("\t"))
        total[family] += 1
        if bool(sources[2]) != expected:
            errors[family, prompt[prompt.index(','):] if ',' in prompt else prompt] += 1
    assert next(lines, None) is None
    print('families', dict(total), 'errors', sum(errors.values()))
    print(errors.most_common(12))
    if '--verify' in flags:
        assert not errors


if __name__ == '__main__':
    run(*sys.argv[1:])
