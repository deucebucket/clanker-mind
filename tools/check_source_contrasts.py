"""Paired source swaps written after the #107 clause and punctuation trial froze."""
from check_source_holdout import score
from check_report_paths import snapshot
from collections import Counter
from pathlib import Path
import ast
import sys
import subprocess


def contrasts():
    # Same action, recipient and predicate wherever possible. Changing only
    # the source must keep the attribution with the original experiencer.
    for w in ("grateful", "happy", "proud", "afraid", "confident", "tired"):
        for sign in (False, True):
            pred = ("not " if sign else "") + w
            for key, mine, theirs in (
                ("letter", f'I wrote to her: "I felt {pred}."', f'She wrote to me: "I felt {pred}."'),
                ("radio", f"Over the radio, I said I was {pred}.", f"Over the radio, Lee said I was {pred}."),
                ("contrast", f"Len sounded certain, but I felt {pred} after the vote.",
                 f"I sounded certain, but Len felt {pred} after the vote."),
                ("recipient", f"I told our guide that I was {pred}.", f"The guide told me that I was {pred}."),
                ("cancel", f"I felt {pred}. My aunt took her answer back.",
                 f"I felt {pred}. I take back what I told you."),
                ("script", f"I said, ‘I felt {pred}.’ It was true.",
                 f"I said, ‘I felt {pred}.’ Those are words from a screenplay."),
                ("question", f"I felt {pred} before we left. Where was the taxi?",
                 f"Did I say I felt {pred} before we left? Where was the taxi?"),
                ("conditional", f"I felt {pred} after we met.", f"I would have felt {pred} if we met."),
                ("doubt", f"I was {pred} during the storm. My neighbor was uncertain.",
                 f"I was {pred} during the storm. I may be misremembering how I felt."),
                ("first_person", f"She asked me to explain. I was {pred}.",
                 f"She asked me to repeat her words. I was {pred}."),
            ):
                yield key, mine, theirs, (w, int(sign), 1)


def main():
    before = snapshot(Path(sys.argv[2]))
    rows = list(contrasts())
    script = "\n\n".join("~ "+s+"\nHow did I say I felt?" for _, a, b, _ in rows for s in (a, b))
    cmd = sys.argv[1:4]+["roles", "reports", "--reports", "--prefer-reports", "--read-only"]
    proc = subprocess.run(cmd, input=script+"\n", text=True, capture_output=True, check=True, timeout=600)
    results = []
    for line in proc.stdout.splitlines():
        record, said, pool = map(ast.literal_eval, line.split("\t"))
        assert not said and not pool
        results.append(record if record[0] else None)
    counts = Counter()
    for (key, _, _, expected), a, b in zip(rows, results[::2], results[1::2], strict=True):
        counts[key, score(a, expected), score(b, None)] += 1
    print(len(rows), dict(counts))
    assert before == snapshot(Path(sys.argv[2]))


if __name__ == "__main__":
    main()
