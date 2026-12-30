"""Contrast two labels for opposite events, then revise one during the chat."""
import ast
from collections import Counter, defaultdict
import os
from pathlib import Path
import subprocess
import sys

from check_scope_bridge import snapshot
from check_meaning_transfer import words

ROOT = Path(__file__).parent
PAIRS = [
    ("pelfin", "vozel", "teacher", "artist", "thanks", "thanked", "thanking"),
    ("bonrik", "malwe", "farmer", "driver", "guides", "guided", "guiding"),
    ("zerlik", "indrel", "skater", "singer", "films", "filmed", "filming"),
    ("kuslet", "sholven", "parent", "child", "hugs", "hugged", "hugging"),
    ("melpir", "tordal", "dancer", "swimmer", "pushes", "pushed", "pushing"),
    ("luven", "bintar", "speaker", "student", "invites", "invited", "inviting"),
    ("rinlet", "skovet", "sailor", "diver", "rescues", "rescued", "rescuing"),
    ("zentar", "cevik", "golfer", "hiker", "follows", "followed", "following"),
]


def cases():
    for i, (x, y, a, b, present, past, doing) in enumerate(PAIRS):
        first = f"the {a} {present} the {b}" if i % 2 else f"the {b} was {past} by the {a}"
        forward = f"What do you call the {a} {doing} the {b}?"
        reverse = f"What do you call the {b} {doing} the {a}?"
        for swap in (False, True):
            teach = [(f"A {x} means that {first}.", x), (f"A {y} means that the {b} {present} the {a}.", y)]
            if swap:
                teach.reverse()
            chat = []
            for n, (statement, term) in enumerate(teach, 1):
                chat.append(("teach", statement, None, f"@review\t{term}\t{n}\t1\ttrue"))
            chat.extend([
                ("detour", "The river has flooded the nearest footpath.", None, ""),
                ("forward", forward, x, ""),
                ("reverse", reverse, y, ""),
                ("wrong", f"What do you call the {a} surprising the {b}?", None, ""),
                ("negated", f"What do you call the {a} not {doing} the {b}?", None, ""),
                ("revise", f"A {x} means that the {a} {present} the pilot.", None, f"@review\t{x}\t8\t2\ttrue"),
                ("obsolete", forward, None, ""),
                ("unchanged", reverse, y, ""),
                ("new", f"What do you call the {a} {doing} the pilot?", x, f"@review\t{x}\t8\t3\tfalse"),
                ("withdrawn", f"What do you call the {a} {doing} the pilot?", None, ""),
            ])
            yield (x, y), chat


def main(binary, bank, engine, mode):
    assert mode in ("direction", "forms")
    env = dict(os.environ, CLANKER_NAMING_CONTRASTS=str(ROOT/"naming_contrasts.tsv"))
    env.pop("CLANKER_EVENT_FORMS", None)
    if mode == "forms":
        env["CLANKER_EVENT_FORMS"] = str(ROOT/"event_forms.tsv")
    data = list(cases())
    feed = "\n\n".join("\n".join(item for _, text, _, review in chat
                                     for item in (text, review) if item) for _, chat in data)
    before = snapshot(Path(bank))
    assert before
    out = subprocess.run([binary, bank, engine, "roles", "volatile-baseline",
                          "--review-terms", "--naming-trace", "--check-direction"],
                         env=env, input=feed+"\n", text=True, capture_output=True, timeout=1800, check=True)
    assert snapshot(Path(bank)) == before
    assert out.stderr.count("reviewed true") == 4*len(data)
    results = iter(out.stdout.splitlines())
    stats = defaultdict(Counter)
    complete = 0
    for labels, chat in data:
        seen, sources, passed = set(), {}, True
        for turn, (kind, text, expected, review) in enumerate(chat, 1):
            seen.add(text)
            name, source, count, said, pool, filled = map(ast.literal_eval, next(results).split("\t"))
            assert not filled and (not said or said in pool)
            if name:
                assert sources[name] == source and count >= 2 and name in pool
            if review:
                _, term, n, _, approve = review.split("\t")
                if approve == "true":
                    sources[term] = int(n)
                else:
                    del sources[term]
            if kind in ("teach", "revise"):
                continue
            assert not words(text).intersection(labels)
            emitted = words(said).intersection(labels)
            correct = said.lower() == expected if expected else not emitted
            passed &= correct
            stats[kind].update(rows=1, proposed=bool(name), exact=bool(expected and correct),
                               wrong=bool(emitted-{expected}), copied=said in seen)
        complete += passed
    assert next(results, None) is None
    print(mode, "all checks in one chat", complete, "of", len(data))
    for k, v in stats.items():
        print(k, dict(v))


if __name__ == "__main__":
    main(*sys.argv[1:])
