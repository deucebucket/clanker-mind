"""Check question graph support. These are external probes, never training."""
from collections import Counter
from itertools import product
from pathlib import Path
import ast
import subprocess
import sys

from check_report_paths import snapshot


def main():
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    probes = []
    for opening, person, (aux, verb) in product(
            ("how", "why", "when", "where", "what"),
            ("you", "we", "they"),
            (("did", "feel"), ("do", "feel"), ("were", "feeling"),
             ("are", "feeling"), ("did", "know"), ("do", "know"))):
        words = [opening, aux, person, verb]
        probes.append(("probe", words))
        for at in range(len(words)):
            probes.append(("unknown", words[:at] + ["qzvunknown"] + words[at+1:]))
    script = "\n".join(" ".join(words) for _, words in probes)
    cmd = sys.argv[1:4] + ["roles", "question-links", "--read-only"]
    result = subprocess.run(cmd, input=script + "\n", capture_output=True,
                            text=True, timeout=300, check=True)
    counts = Counter()
    for (kind, words), line in zip(probes, result.stdout.splitlines(), strict=True):
        rows = ast.literal_eval(line)
        assert len(rows) == len(words) + 1 and all(len(r) == 3 for r in rows)
        assert all(a == b for a, b, _ in rows[2:])
        connected = any(all(row[i] for row in rows) for i in (0, 1))
        distant = all(row[2] == 0 for row in rows)
        if kind == "unknown":
            assert not connected
            start = words.index("qzvunknown")
            assert all(a == b == 0 for a, b, _ in rows[start:start+3])
        elif words[0] == "how" and words[2] == "you":
            print(words, rows)
        counts[kind, connected, distant] += 1
    assert before == snapshot(bank)
    print(len(probes), counts)


if __name__ == "__main__":
    main()
