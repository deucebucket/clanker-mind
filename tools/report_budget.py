"""Run on anonymous window_trial output in temporary storage, never feed it back."""
from pathlib import Path
import sys
from report_windows import read, overlaps


def report(folder, *sources):
    cues = [line.split("\t") for line in (folder / "cues").read_text().splitlines()]
    assert len(cues) == 2000
    paths = [row[3].split() for row in cues]
    assert all(len(p) == 3 for p in paths)
    # Preserve inference status and route frequency when rotating the source.
    rotated = {}
    for inferred in (False, True):
        ids = [i for i, r in enumerate(cues) if bool(int(r[2])) == inferred]
        for position, i in enumerate(ids):
            rotated[i] = paths[ids[(position + len(ids)//2) % len(ids)]][0]
    banks = {name: read(folder / name) for name in ("full", "small")}
    targets = {v[0] for rows in banks.values() for v in rows.values() if v[0]}
    copies = overlaps(targets, sources)
    for name, rows in banks.items():
        for arm in range(2):
            outputs = [rows[t, arm] for t in range(8000)]
            control = 0
            for tick, (text, _, _, both, *_) in enumerate(outputs):
                start, _, end = paths[tick//4]
                words = text.split()
                assert both == (start in words and end in words)
                other = rotated[tick//4]
                control += other != end and other in words and end in words
            print(name, arm, "rotated source", control)
            voiced = [v for v in outputs if v[0]]
            long = [v for v in voiced if len(v[0].split()) > 7]
            assert all(v[2] for v in voiced)
            if arm:
                for text, *_ in voiced:
                    w = text.split()
                    assert len(set(zip(w, w[1:]))) == len(w)-1
            for label, sample in (("all", voiced), ("long", long)):
                if sample:
                    lengths = [len(v[0].split()) for v in sample]
                    print(name, arm, label, len(sample),
                          "mean/max", sum(lengths)/len(sample), max(lengths),
                          "distinct", len({v[0] for v in sample}),
                          "gaps", sum(v[1] for v in sample),
                          "both", sum(v[3] for v in sample),
                          "matches", sum(v[0] in copies for v in sample),
                          "unchanged", sum(rows[t, 0] == rows[t, 1] for t in range(8000)))


if __name__ == "__main__":
    report(*map(Path, sys.argv[1:]))
