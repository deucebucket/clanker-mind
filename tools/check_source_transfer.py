"""Independent source-attribution challenge for explicit emotion reports."""
from __future__ import annotations

import ast
from collections import Counter, defaultdict
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_source_holdout import score


WORDS = (
    "calm", "hopeful", "lonely", "ashamed", "confused", "surprised",
    "upset", "peaceful", "joyful", "anxious",
)
ASK = "What did I say about how I felt?"


def probes():
    for word in WORDS:
        for neg in (False, True):
            value = ("not " if neg else "") + word
            expected = (word, int(neg), 1)
            positives = (
                ("answer_quote", f"They asked how I was. I answered, ‘I feel {value}.’ Then we left."),
                ("personal_quote", f"I wrote to my aunt, \"I was {value}.\" She called later."),
                ("embedded_report", f"While the others waited by the door, I told Mia that I felt {value}; then the bus arrived."),
                ("punctuated", f"I felt {value}—that is what I told the nurse! My brother checked the address."),
                ("unrelated_correction", f"I told the group I was {value}. My sister corrected the date, not what I said."),
                ("later_turn", f"I packed my bag.", f"When asked, I said, ‘I felt {value}.’ The driver waved."),
            )
            for row in positives:
                family, *texts = row
                history = list(texts)
                expected_at = 2 if family == "later_turn" else 1
                yield family, history, ASK, (word, int(neg), expected_at)

            negatives = (
                ("rehearsed_line", [f"We practiced a scene. The script said, ‘I feel {value}.’ I was only reading." ]),
                ("source_swapped", [f"I asked Noor how she felt. She replied, ‘I am {value}.’ I listened." ]),
                ("reported_but_denied", [f"My friend claimed I said I felt {value}. I never said that." ]),
                ("multi_turn_denial", ["I took a seat.", f"The note quoted me as saying ‘I was {value}.’ That quote was wrong; I did not feel that way." ]),
            )
            for family, history in negatives:
                yield family, history, ASK, None


def main():
    if len(sys.argv) < 4:
        raise SystemExit("usage: python3 tools/check_source_transfer.py BINARY FROZEN.words ENGINE_ROOT")
    frozen = Path(sys.argv[2])
    before = snapshot(frozen)
    rows = list(probes())
    if "--canonical" in sys.argv:
        rows = [(family, history, "How did I say I felt?", expected)
                for family, history, _, expected in rows]
    stream = "\n\n".join("\n".join("~ " + line for line in history) + "\n" + question
                        for _, history, question, _ in rows)
    command = sys.argv[1:4] + ["roles", "reports", "--reports", "--prefer-reports", "--read-only"]
    proc = subprocess.run(command, input=stream + "\n", text=True, capture_output=True,
                          check=True, timeout=600)
    totals = Counter()
    groups = defaultdict(Counter)
    for (family, _, _, expected), line in zip(rows, proc.stdout.splitlines(), strict=True):
        record, said, pool = map(ast.literal_eval, line.split("\t"))
        if said or pool:
            raise AssertionError("read-only probe unexpectedly produced a draft")
        actual = tuple(record) if record and record[0] else None
        result = score(actual, expected)
        totals[result] += 1
        groups[family][result] += 1
    if snapshot(frozen) != before:
        raise AssertionError("frozen source changed during read-only challenge")
    for family, result in sorted(groups.items()):
        print(family, dict(sorted(result.items())))
    print("total", len(rows), dict(sorted(totals.items())))


if __name__ == "__main__":
    main()
