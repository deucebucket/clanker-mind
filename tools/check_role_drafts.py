"""Shadow comparison on actual frozen draft pools. Does not generate or learn replies."""

from collections import Counter, defaultdict
import math
import sys

from check_dialogue_search import groups, read
from check_role_positions import positions

# Word roles from the existing parser. Closed grammatical categories cannot
# count as agreements. Missing evidence is never a vote against a candidate.
CONTENT = {"thing", "action", "describer"}


def evidence(rows):
    """One entry per occurrence. Keep roles separate even within one clause."""
    clauses = defaultdict(set)
    for c, _, w, part, *_ in rows:
        if part in CONTENT:
            clauses[c].add(w)
    for c, _, w, part, sure, n, v, _, (left, right) in rows:
        if part not in CONTENT or not (n and v):
            continue
        fixed = sure and part in ("thing", "action")
        if fixed:
            score = math.log(4) if part == "thing" else -math.log(4)
        else:
            score = left + right
        yield w, clauses[c] - {w}, score, fixed


def view(rows, previous=None):
    result = defaultdict(set)
    for w, near, score, fixed in evidence(rows):
        if not fixed and previous:
            # Carry only role evidence with a second overlapping cue.
            # A recently explicit role beats the historical majority.
            related = [
                (history, age)
                for history, age in previous.get(w, [])
                if history[0] & near
            ]
            if related:
                prior = sum(
                    max(-2.0, min(2.0, old)) * 0.85**age for (_, old), age in related
                )
                score += max(-2.0, min(2.0, prior))
        if abs(score) >= math.log(2):
            result[w].add(1 if score > 0 else -1)
    return {
        word: next(iter(roles)) for word, roles in result.items() if len(roles) == 1
    }


def compare(left, right):
    same, shift = [], []
    for w in sorted(left.keys() & right.keys()):
        (same if left[w] == right[w] else shift).append(w)
    return same, shift


def main(binary, bank, prefix):
    data = list(read(prefix, 0))
    chats = groups()
    strings = [s for _, turns, _ in chats for s in turns]
    strings.extend(s for *_, pool in data for s, _, _ in pool)
    parsed = positions(binary, bank, strings)
    for use_history in (False, True):
        totals = Counter()
        for i, j, _, final, _, said, pool in data:
            turns = chats[i][1]
            past = defaultdict(list)
            if use_history:
                for k, text in enumerate(turns[:j]):
                    for w, near, old, _ in evidence(parsed[text]):
                        past[w].append(((near, old), j - k))
            left = view(parsed[turns[j]], past)

            def alignment(s):
                return compare(left, view(parsed[s]))

            def rank(row):
                s, score, _ = row
                same, shift = alignment(s)
                return (not shift, bool(same), score)

            if not pool:
                continue
            best = max(reversed(pool), key=rank)[0]
            before = alignment(said)
            after = alignment(best)
            totals.update(
                rows=1,
                conflict=bool(before[1]),
                remaining=bool(after[1]),
                changed=said != best,
                final_changed=final and said != best,
                final_match=final and bool(after[0]),
                final_conflict=final and bool(before[1]),
            )
            if final and (best != said or before[1]):
                print(i, said, before, "=>", best, after)
        print(use_history, dict(totals))


if __name__ == "__main__":
    main(*sys.argv[1:])
