"""test system diagnostic for #62. Mentioning an option is necessary for explicit naming only."""
import ast
from collections import Counter, defaultdict
from itertools import product
from pathlib import Path
import re
import subprocess
import sys

from check_report_paths import snapshot


def probes():
    choices = (
        ("marigolds","violets"),("roses","tulips"),("cats","dogs"),("tea","coffee"),
        ("chocolate","vanilla"),("red","blue"),("rain","snow"),("winter","summer"),
        ("mystery","romance"),("history","science"),("jazz","rock"),("piano","guitar"),
        ("chess","checkers"),("pizza","burgers"),("rice","pasta"),("mountains","beaches"),
        ("trains","planes"),("cars","bikes"),("painting","drawing"),("swimming","running"),
        ("movies","books"),("apples","oranges"),("hiking","camping"),("sunrise","sunset"))
    openings = {"bare":"", "thanks":"Thanks for helping. ", "repair":"No need to apologize. "}
    for pair, reverse, opening, explicit in product(choices, (False,True), openings, (False,True)):
        a,b = pair[::-1] if reverse else pair
        history = f"I'm trying to decide between {a} and {b}."
        question = f"Which would you choose, {a} or {b}?" if explicit else "Which of the two would you choose?"
        yield pair, reverse, opening, explicit, history, openings[opening]+question


def mentions(text, pair):
    return frozenset(re.findall("[a-z]+",text.lower())).intersection(pair)


def main():
    before = snapshot(Path(sys.argv[2]))
    rows = list(probes())
    data = "\n\n".join(h+"\n"+q for *_,h,q in rows)
    assert len(rows) == len(set((h,q) for *_,h,q in rows)) == 288
    result = subprocess.run(sys.argv[1:4]+["roles","trace"], input=data+"\n",
                            text=True,check=True,capture_output=True,timeout=2400)
    assert snapshot(Path(sys.argv[2])) == before
    lines = iter(result.stdout.splitlines())
    groups = defaultdict(Counter)
    total,seen = Counter(),{}
    for pair, reverse, opening, explicit, history, question in rows:
        first = next(lines)
        _,raw=next(lines).split("\t")
        pool=ast.literal_eval(raw)
        assert first == seen.setdefault(history,first)
        for text,score,terms in pool:
            assert len(terms)==14 and abs(sum(x for k,x in terms)-score)<1e-8
        def pick(ignore=None):
            if not pool:
                return ""
            def score(draft):
                if not ignore:
                    return draft[1]
                # Rust folds terms left to right and chooses the last exact tie.
                value = 0.
                for key, term in draft[2]:
                    if key!=ignore:
                        value += term
                return value
            return max(reversed(pool),key=score)[0]
        winner=pick()
        without=pick("agrees")
        words=mentions(winner,pair)
        counter=mentions(without,pair)
        reachable=any(mentions(d[0],pair) for d in pool)
        prefix=tuple(winner.lower().split()[:3])
        shared=sum(tuple(d[0].lower().split()[:3])==prefix for d in pool)
        for counts in (groups[opening,explicit],total):
            counts.update(rows=1, drafts=len(pool), any_name=int(reachable), winner_name=int(bool(words)),
                          one_name=int(len(words)==1), lost_in_rank=int(reachable and not words),
                          changed=int(without!=winner), gained=int(bool(counter) and not words),
                          lost=int(bool(words) and not counter), common_start=int(shared>=3),
                          silent=int(not winner), copied=int(winner.strip() in (history,question)))
        print(pair,reverse,opening,explicit,shared,reachable,repr(winner),repr(without))
    assert next(lines,None) is None
    for key,counts in groups.items():
        print(key,dict(counts))
    print("overall",dict(total))


if __name__=="__main__":
    main()
