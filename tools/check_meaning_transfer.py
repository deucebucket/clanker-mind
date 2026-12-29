"""Synthetic definition follow-ups. Lexical coverage is only a diagnostic."""
import ast
from collections import Counter
from pathlib import Path
import os
import re
import subprocess
import sys

from check_scope_bridge import snapshot


def words(text):
    return set(re.findall("[a-z]+", text.lower()))


def panel():
    path = Path(__file__).with_name("meaning_transfer.tsv")
    seen = set()
    for n, line in enumerate(path.read_text().splitlines(), 1):
        label, term, required, first, second, question = line.split("\t")
        assert label in ("ask", "hold") and term.isalpha(), n
        pair = {w.strip() for w in required.split(",")}
        assert len(pair) == 2 and pair <= words(first+" "+second), n
        assert term.lower() in words(first+" "+second), n
        turns = (first, second, question)
        assert turns not in seen, n
        seen.add(turns)
        yield label, term.lower(), pair, turns


def run(binary, bank, engine, *flags):
    rows = list(panel())
    assert Counter(r[0] for r in rows) == Counter(ask=24, hold=24)
    data = "\n\n".join("\n".join(turns) for *_, turns in rows)
    before = snapshot(Path(bank))
    mode = ["volatile-baseline"] if "--volatile" in flags else ["baseline"]
    out = subprocess.run([binary, bank, engine, "roles", *mode, "--meaning-trace"], input=data+"\n",
                         env=dict(os.environ, CLANKER_SEARCH_STAGES="1"),
                         text=True, capture_output=True, check=True, timeout=1200)
    assert snapshot(Path(bank)) == before
    traces = out.stderr.split("end-meaning-turn")
    assert len(traces) == 3*len(rows)+1
    lines = iter(out.stdout.splitlines())
    for label in ("ask", "hold"):
        assert sum(allowed == label and term in words(q)
                   for allowed,term,_,(_,_,q) in rows) == 12
    counts = {"ask": Counter(), "hold": Counter()}
    sources = {}
    for i, (label, term, pair, turns) in enumerate(rows):
        for _ in turns:
            links, topic, said, pool, filled = map(ast.literal_eval, next(lines).split("\t"))
            assert said in pool or not said
        key = label, "named" if term in words(turns[-1]) else "indirect"
        recalled = {word for word, _, _ in links}
        own = {word for word, via, local in links if local and via == term}
        stages = [dict(ast.literal_eval(line[9:])) for line in traces[3*i+2].splitlines()
                  if line.startswith("evidence ")]
        assert len(stages) == 1, (i, len(stages))
        flags = [stages[0].get(w, 0) for w in pair]
        assert pair & recalled <= stages[0].keys()
        sources.setdefault(key, Counter()).update(
            rows=1, recall_any=bool(pair & recalled), recall_both=pair <= recalled,
            via_term=bool(pair & own), topic_any=bool(pair.intersection(topic)),
            early=bool(pair.intersection(w for w, _, _ in links[:12])),
            known=any(f & 1 for f in flags), used=any(f & 2 for f in flags),
            boosted=any(f & 4 for f in flags), picked=any(f & 8 for f in flags),
            finished=any(f & 16 for f in flags),
            draft_any=any(pair & words(draft) for draft in pool))
        overlap = len(words(said) & pair)
        counts[label].update(rows=1, drafts=len(pool), said=bool(said), label=term in words(said),
                             copied=said in turns, direct=filled, one=overlap==1, both=overlap==2,
                             available=any(pair <= words(draft) for draft in pool),
                             any_hint=any(pair & words(draft) for draft in pool))
        print(i+1,label,repr(said))
    assert next(lines,None) is None
    for key, result in sources.items():
        print(*key, dict(result))
    for key, result in counts.items():
        print(key, dict(result))


if __name__=="__main__":
    run(*sys.argv[1:])
