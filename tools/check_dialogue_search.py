"""Replay independent chats on a frozen bank or compare two captured searches.

Run with BINARY BANK ENGINE WORK PREFIX (twice per bank), optionally add --visitor-subject after PREFIX and compare with
--compare ORIGINAL_PREFIX EXTENDED_PREFIX. WORK=0 preserves the original search.
"""

import ast
from collections import Counter
import math
from pathlib import Path
import re
from statistics import median
import subprocess
import sys

from check_scope_bridge import snapshot
from depth_blind import cases


def groups():
    rows = list(cases())
    assert Counter(r[0] for r in rows) == dict.fromkeys(
        ("brief", "compare", "plan", "explain"), 6
    )
    assert all(3 <= len(h) <= 5 and 2 <= len(keys) <= 5 for _, h, keys in rows)
    assert len({tuple(h) for _, h, _ in rows}) == len(rows)
    return rows


def run(binary, bank, engine, work, prefix, *options, scenarios=groups):
    assert options in (
        (),
        ("--visitor-subject",),
        ("--visitor-subject", "--thread-roles"),
    )
    data = "\n\n".join("\n".join(h) for _, h, _ in scenarios()) + "\n"
    path = Path(bank)
    before = snapshot(path)
    assert path.is_file() and before
    try:
        with open(prefix + ".out", "x") as out, open(prefix + ".err", "x") as err:
            subprocess.run(
                [binary, bank, engine, "roles", "depth", work, *options],
                input=data,
                text=True,
                stdout=out,
                stderr=err,
                check=True,
                timeout=3600,
            )
    finally:
        assert snapshot(path) == before
    list(read(prefix, int(work), scenarios))


def tokens(s):
    return re.findall(r"[\w']+", s.lower())


def read(prefix, work, scenarios=groups):
    results = iter(Path(prefix + ".out").read_text().splitlines())
    timings = iter(Path(prefix + ".err").read_text().splitlines())
    assert next(timings).startswith("settled=")
    for i, (label, turns, keys) in enumerate(scenarios()):
        for j, line in enumerate(turns):
            filled, said, pool = map(ast.literal_eval, next(results).split("\t"))
            counts = Counter()
            evidence = {}
            mask = None
            for t in timings:
                if t == "attribute-gap":
                    assert not filled and not said and pool
                    counts["attribute_gap"] += 1
                    continue
                if t.startswith("role-mask "):
                    assert mask is None and not filled
                    mask = ast.literal_eval(t.partition(" ")[2])
                    assert len(mask) == len(pool) and set(mask) <= {0, 1}
                    continue
                if t.startswith("evidence "):
                    assert not evidence
                    evidence = dict(ast.literal_eval(t.partition(" ")[2]))
                    continue
                tag, *values = t.split()
                if tag == "turn-us":
                    counts["us"] = int(values[0])
                    break
                assert tag == "rounds", t
                rounds, spent, pending, done, extended = map(int, values)
                if work:
                    assert spent <= work and (not pending or spent + pending > work)
                else:
                    assert rounds <= 23 and not extended
                counts.update(
                    searches=1, expanded=spent, finished=done, extended=extended
                )
            assert counts["us"] > 0 and (counts["searches"] or filled)
            for _, score, terms in pool:
                assert len(terms) == 14 and abs(score - sum(v for _, v in terms)) < 1e-8
            candidates = [] if counts["attribute_gap"] else pool
            if mask is not None:
                counts["role_conflicts"] = 1
                if any(mask):
                    counts["role_replaced"] = 1
                    candidates = [d for d, allowed in zip(pool, mask) if allowed]
            assert (
                said == max(reversed(candidates), key=lambda r: r[1], default=("",))[0]
            )
            words = tokens(said)
            long = sum(len(tokens(s)) > 22 for s, _, _ in pool)
            counts.update(
                turns=1,
                drafts=len(pool),
                long_drafts=long,
                long_winners=len(words) > 22,
                words=len(words),
                silent=not said,
                topic=bool(set(keys).intersection(words)),
                topic_available=any(set(keys).intersection(tokens(d[0])) for d in pool),
                two_available=any(
                    len(set(keys).intersection(tokens(d[0]))) >= 2 for d in pool
                ),
                copied=bool(words) and any(words == tokens(u) for u in turns[: j + 1]),
                repeated=len(set(zip(words, words[1:], words[2:]))) < len(words) - 2,
            )
            if evidence:
                # Intersect only after scoring. The topic list never enters search.
                for stage, mask in [
                    ("pull", 0),
                    ("known", 1),
                    ("used", 2),
                    ("positive", 4),
                    ("picked", 8),
                    ("finished_topic", 16),
                ]:
                    counts[stage] = int(
                        any(
                            k in evidence and (mask == 0 or evidence[k] & mask)
                            for k in keys
                        )
                    )
            yield i, j, label, j + 1 == len(turns), counts, said, pool
    assert next(results, None) is None and next(timings, None) is None


def summary(rows):
    c = sum((r[4] for r in rows), Counter())
    times = sorted(r[4]["us"] for r in rows)
    return {
        k: c[k]
        for k in (
            "turns",
            "searches",
            "expanded",
            "finished",
            "extended",
            "drafts",
            "role_conflicts",
            "role_replaced",
            "long_drafts",
            "long_winners",
            "words",
            "silent",
            "topic",
            "topic_available",
            "two_available",
            "copied",
            "repeated",
        )
    } | {
        "median_ms": round(median(times) / 1000),
        "p95_ms": round(times[math.ceil(0.95 * len(times)) - 1] / 1000),
    }


def compare(a, b, work="7800"):
    left, right = list(read(a, 0)), list(read(b, int(work)))
    for label, rows in [("original", left), ("extended", right)]:
        print(label, summary(rows))
        print("final", summary([r for r in rows if r[3]]))
    changed = Counter()
    diverged = set()
    for x, y in zip(left, right, strict=True):
        assert x[:4] == y[:4]
        i, j, label, final = x[:4]
        changed["pool"] += x[6] != y[6]
        changed["winner"] += x[5] != y[5]
        changed["final"] += final and x[5] != y[5]
        if i not in diverged:
            changed["matched_history"] += 1
            changed["matched_changed_pool"] += x[6] != y[6]
        if final or x[5] != y[5]:
            print(
                i,
                j,
                label,
                "final" if final else "earlier",
                repr(x[5]),
                "=" if x[5] == y[5] else repr(y[5]),
            )
        if x[5] != y[5]:
            diverged.add(i)
    print(dict(changed), "changed_chats", len(diverged))


def stages(prefix, work="0"):
    rows = list(read(prefix, int(work)))
    assert all("pull" in r[4] for r in rows)
    for name, subset in [("all", rows), ("final", [r for r in rows if r[3]])]:
        print(
            name,
            len(subset),
            {
                k: sum(r[4][k] for r in subset)
                for k in (
                    "pull",
                    "known",
                    "used",
                    "positive",
                    "picked",
                    "finished_topic",
                    "topic_available",
                    "topic",
                )
            },
        )
    for i, _, _, final, c, _, _ in rows:
        if final:
            print(
                i,
                [
                    key
                    for key in (
                        "pull",
                        "known",
                        "used",
                        "positive",
                        "picked",
                        "finished_topic",
                        "topic_available",
                        "topic",
                    )
                    if c[key]
                ],
            )


if __name__ == "__main__":
    if sys.argv[1] == "--stages":
        stages(*sys.argv[2:])
    elif sys.argv[1] == "--compare":
        compare(*sys.argv[2:])
    else:
        run(*sys.argv[1:])
