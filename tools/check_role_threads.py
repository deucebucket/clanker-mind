"""Transfer roles only across a second shared cue. Test intentional shifts separately."""

from collections import Counter, defaultdict
import math
import sys

from check_role_positions import positions
from check_role_drafts import CONTENT, compare
from check_dialogue_search import groups, read


def uses(rows):
    clauses = defaultdict(set)
    for c, _, w, part, *_ in rows:
        if part in CONTENT:
            clauses[c].add(w)
    for c, _, w, part, sure, n, v, _, (left, right) in rows:
        if part not in CONTENT:
            continue
        direct = 1 if part == "thing" else -1 if part == "action" else 0
        score = left + right / 4
        local = (1 if score > 0 else -1) if abs(score) >= math.log(2) else 0
        # Require two agreeing indications to publish a contextual cue.
        resolved = direct if sure else local
        confirmed = bool(direct and direct == local)
        yield w, clauses[c] - {w}, resolved, confirmed, sure, bool(n and v)


def context(turns):
    prior = defaultdict(set)
    for rows in turns:
        for w, near, role, confirmed, _, _ in uses(rows):
            if confirmed:
                for other in near:
                    prior[w, other].add(role)
    return prior


def resolve(rows, prior, ambiguous=False):
    selected = defaultdict(set)
    for w, near, role, confirmed, sure, dual in uses(rows):
        if ambiguous and not dual:
            continue
        if not (sure or confirmed) and prior:
            past = set().union(*(prior.get((w, other), set()) for other in near))
            if len(past) == 1:
                role = next(iter(past))
        if role:
            selected[w].add(role)
    return {w: next(iter(v)) for w, v in selected.items() if len(v) == 1}


def main(binary, bank, prefix):
    from role_threads_blind import cases

    items = list(cases())
    assert len(set(w for w, *_ in items)) >= 20
    data = list(read(prefix, 0))
    chats = groups()
    strings = [s for _, turns, _, _ in items for s in turns]
    strings.extend(s for _, _, s, _ in items)
    strings.extend(s for _, turns, _ in chats for s in turns)
    strings.extend(s for *_, pool in data for s, _, _ in pool)
    parsed = positions(binary, bank, strings)
    for mode in (False, True):
        totals = Counter()
        for w, turns, draft, expected in items:
            assert expected in ("same", "shift")
            for s in [turns[0], turns[-1], draft]:
                assert sum(t[2] == w for t in parsed[s]) == 1, (w, s)
            prior = context([parsed[s] for s in turns[:-1]]) if mode else {}
            a = resolve(parsed[turns[-1]], prior).get(w)
            b = resolve(parsed[draft], {}).get(w)
            outcome = "open" if not a or not b else "same" if a == b else "shift"
            totals[expected, outcome] += 1
        print("threads", mode, dict(totals))
        turns = Counter()
        for i, j, _, final, _, said, pool in data:
            text = chats[i][1]
            past = context([parsed[t] for t in text[:j]]) if mode else {}
            source = resolve(parsed[text[j]], past, True)

            def align(s):
                return compare(source, resolve(parsed[s], {}, True))

            matched, shift = align(said) if said else ([], [])
            turns.update(
                total=1, conflicts=bool(shift), final_conflicts=final and bool(shift)
            )
            if not shift:
                continue
            options = []
            for candidate, score, _ in pool:
                same, miss = align(candidate)
                if not miss and set(same) & set(shift):
                    options.append((candidate, score))
            if options:
                turns.update(changed=1, final_changed=final)
                print(
                    i,
                    j,
                    shift,
                    said,
                    "=>",
                    max(reversed(options), key=lambda row: row[1])[0],
                )
        print("drafts", mode, dict(turns))


if __name__ == "__main__":
    main(*sys.argv[1:])
