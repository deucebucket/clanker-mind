"""Only visitor turns enter the mind. Withhold all synthetic comparison drafts."""

import sys
from check_dialogue_search import read, run, summary
from role_threads_blind import cases


def threads():
    rows = {}
    for w, h, _, _ in cases():
        rows[tuple(h)] = w
    assert len(rows) == 42 and len(set(rows.values())) == 21
    return [(w, h, (w,)) for h, w in rows.items()]


def main(binary, bank, engine, prefix):
    run(
        binary,
        bank,
        engine,
        "0",
        prefix,
        "--visitor-subject",
        "--thread-roles",
        scenarios=threads,
    )
    results = list(read(prefix, 0, threads))
    final = [r for r in results if r[3]]
    print(summary(results))
    print(summary(final))
    for i, j, w, end, counts, said, pool in results:
        if end or counts["role_conflicts"]:
            print(i, j, w, counts["role_replaced"], repr(said))
        if counts["role_replaced"]:
            print("previous choice", max(reversed(pool), key=lambda d: d[1])[0])


if __name__ == "__main__":
    main(*sys.argv[1:])
