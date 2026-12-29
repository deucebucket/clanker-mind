"""Compare two public word walks. Run only on disposable offline output."""
from pathlib import Path
import re
import sys


def read(path):
    rows = {}
    for line in path.read_text().splitlines():
        tick, arm, gap, end, both, text, *raw = line.split("\t")
        key = int(tick), int(arm)
        assert key not in rows
        rows[key] = (text, gap == "true", end == "true", both == "true", *raw)
    assert len(rows) == 16000
    return rows


def overlaps(targets, sources):
    """Exact contiguous matches inside a turn or paragraph, ignoring punctuation."""
    trie = {}
    for text in targets:
        node = trie
        for word in text.split():
            node = node.setdefault(word, {})
        node[None] = text
    found = set()
    for index, path in enumerate(sources):
        for part in path.read_text().split("\n" if index == 0 else "\n\n"):
            words = re.findall(r"[\w]+(?:'[\w]+)*", part.lower().replace("’", "'"))
            for i, word in enumerate(words):
                node = trie.get(word)
                if not node:
                    continue
                for j in range(i + 1, min(i + 7, len(words))):
                    node = node.get(words[j])
                    if not node:
                        break
                    if None in node:
                        found.add(node[None])
    return found


def report(folder, *sources):
    paths = [r.split("\t")[3].split() for r in (folder / "cues").read_text().splitlines()]
    assert len(paths) == 2000 and all(len(p) == 3 for p in paths)
    banks = {name: read(folder / name) for name in ("baseline", "recent", "small")}
    texts = {v[0] for rows in banks.values() for v in rows.values() if v[0]}
    copies = overlaps(texts, sources)
    for arm in range(2):
        for name, rows in banks.items():
            samples = [rows[tick, arm] for tick in range(8000)]
            voiced = [row for row in samples if row[0]]
            if len(samples[0]) > 4:
                both_possible = 0
                two_possible = 0
                for tick, row in enumerate(samples):
                    path = paths[tick // 4]
                    walks = [set(w.split()) for w in row[4].split("|")]
                    assert len(walks) == 3
                    both = any({path[0], path[2]} <= w for w in walks)
                    assert not row[3] or both
                    both_possible += both
                    two_possible += any(len(set(path) & w) >= 2 for w in walks)
                print(name, arm, "raw both / any two", both_possible, two_possible)
            print(name, arm, "voiced", len(voiced), "unique", len({r[0] for r in voiced}),
                  "gap/end/both", *(sum(r[i] for r in voiced) for i in range(1, 4)),
                  "overlap", sum(r[0] in copies for r in voiced),
                  ">=5 words", sum(len(r[0].split()) >= 5 for r in voiced),
                  "overlap >=5", sum(r[0] in copies and len(r[0].split()) >= 5 for r in voiced))
        changes = [t for t in range(8000)
                   if banks["baseline"][t, arm][:4] != banks["recent"][t, arm][:4]]
        if len(banks["baseline"][0, arm]) > 4:
            diffs = sum(a != b for t in range(8000)
                        for a, b in zip(banks["baseline"][t, arm][4].split("|"),
                                        banks["recent"][t, arm][4].split("|"), strict=True))
            print("raw walk changes", arm, diffs)
        print("changed", arm, len(changes), "first ticks", changes[:5])


if __name__ == "__main__":
    report(*map(Path, sys.argv[1:]))
