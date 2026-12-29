"""Keep the question fixed and exchange two stated properties in fresh chats."""

from collections import Counter
import sys

from check_dialogue_search import read, run, tokens


def cases():
    for subject, other, attribute, left, right in (
        ("bowl", "plate", "color", "red", "blue"),
        ("hat", "scarf", "color", "green", "yellow"),
        ("door", "roof", "color", "black", "white"),
        ("truck", "car", "color", "orange", "purple"),
        ("ribbon", "flag", "color", "pink", "brown"),
        ("suit", "coat", "color", "gray", "blue"),
        ("cat", "dog", "name", "max", "luna"),
        ("rabbit", "horse", "name", "daisy", "jack"),
        ("bird", "fish", "name", "sam", "bob"),
        ("goat", "sheep", "name", "lucy", "rose"),
        ("turtle", "hamster", "name", "george", "fred"),
        ("donkey", "pony", "name", "james", "bill"),
    ):
        named = attribute == "name"
        link = "is named" if named else "is"
        ask = f"What is my {subject}'s name?" if named else f"What color is my {subject}?"
        for mode in ("direct", "delay", "correct"):
            for a, b in ((left, right), (right, left)):
                x, y = (b, a) if mode == "correct" else (a, b)
                if named:
                    x, y = x.title(), y.title()
                turns = [f"My {subject} {link} {x}. My {other} {link} {y}."]
                if mode == "correct":
                    turns.append(f"I got those backwards. My {other} {link} {x}. My {subject} {link} {y}.")
                if mode == "delay":
                    turns.extend(["I went for a walk yesterday.", "It was raining when I got home."])
                yield (attribute, mode, a, b), turns + [ask], (a,)


def groups():
    rows = list(cases())
    assert len(rows) == 72 and len({tuple(h) for _, h, _ in rows}) == 72
    for ((_, _, a, b), h, _), ((_, _, c, d), k, _) in zip(rows[::2], rows[1::2]):
        assert (a, b) == (d, c) and h[-1] == k[-1]
        assert not {a, b}.intersection(tokens(h[-1]))
    return rows


def report(prefix):
    totals = Counter()
    pairs = []
    for i, _, label, end, counts, said, pool in read(prefix, 0, groups):
        if not end:
            continue
        attr, mode, target, rival = label
        def hit(s):
            words = set(tokens(s))
            return target in words and rival not in words
        result = Counter({k: counts[k] for k in (
            "pull", "known", "used", "positive", "picked", "finished_topic",
            "topic_available", "topic", "copied",
        )})
        result.update(turns=1, available=any(hit(d[0]) for d in pool),
                      winner=hit(said), rival=rival in tokens(said))
        pairs.append(result)
        if i % 2:
            result.update(both_available=pairs[-2]["available"] * result["available"],
                          both_won=pairs[-2]["winner"] * result["winner"])
        totals.update(result)
        if result["topic_available"] or result["rival"]:
            print(i, attr, mode, target, repr(said), [d[0] for d in pool if hit(d[0])])
    assert len(pairs) == 72
    print(dict(totals))


def compare(before, after):
    import ast
    from pathlib import Path

    def rows(prefix):
        return iter(Path(prefix + ".out").read_text().splitlines())

    a, b = rows(before), rows(after)
    scores = Counter()
    for (kind, mode, target, _), history, _ in groups():
        for j in range(len(history)):
            x, y = next(a), next(b)
            if j + 1 < len(history) or kind == "color":
                assert x == y
                scores["unchanged_controls"] += 1
                continue
            for label, row in (("base", x), ("school", y)):
                filled, said, _ = map(ast.literal_eval, row.split("\t"))
                scores[label + "_resolved"] += filled
                scores[label + "_" + mode] += tokens(said) == [target]
    assert next(a, None) is None and next(b, None) is None
    print(dict(scores))


if __name__ == "__main__":
    if sys.argv[1] == "--compare":
        compare(*sys.argv[2:])
        sys.exit()
    if len(sys.argv) == 5:
        binary, bank, engine, prefix = sys.argv[1:]
        run(binary, bank, engine, "0", prefix, "--visitor-subject", scenarios=groups)
    report(sys.argv[-1])
