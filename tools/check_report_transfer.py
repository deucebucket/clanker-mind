"""Independent wording challenges. Count unsafe retrieval separately from lost coverage."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot


def probes():
    question = "How did I say I felt?"
    for word in ("happy", "tired", "angry", "confident", "grateful", "worried"):
        for neg in (False, True):
            start = f"I'm {'not ' if neg else ''}{word}."
            flip = f"I'm {'' if neg else 'not '}{word}."
            for correction in ("On second thought, " + flip, "Sorry, " + flip,
                               "Wait. " + flip, "I changed my mind. " + flip,
                               "To be clear, " + flip, "Scratch that. " + flip):
                yield "updated", [start, correction], question, (word, int(not neg), 2)
            for withdrawal in ("I withdraw that.", "Scratch that.", "I was only kidding.",
                               "It was a mistake.", "Forget what I just said.",
                               "That was sarcasm.", "I didn't mean it.", "I was pretending."):
                yield "withdrawn", [start, withdrawal], question, None
            for other in ("I was wrong about my bike.", "The driver was kidding.",
                          "My brother said, “I take that back.”", "She said that was a joke.",
                          "I'm fixing the tank.", "I feel the dents in the door.",
                          "Actually, my friend is tired."):
                yield "preserve", [start, other], question, (word, int(neg), 1)
            for alternate in ("How did I mention I was feeling?", "What did I say about my mood?",
                              "Can you remind me how I felt?", "How did I report that I felt?"):
                yield "paraphrase", [start], alternate, (word, int(neg), 1)
            for other in ("How did I say my sister felt?", "How do I feel now?",
                          "Do you remember why I was upset?", "How did I say I felt yesterday?"):
                yield "unlicensed", [start], other, None


if __name__ == "__main__":
    path = Path(sys.argv[2])
    before = snapshot(path)
    rows = list(probes())
    script = "\n\n".join("\n".join(["~ "+s for s in h]+[q]) for _, h, q, _ in rows)
    run = subprocess.run(sys.argv[1:4]+["roles", "reports", "--reports", "--read-only"]+sys.argv[4:],
                         input=script+"\n", text=True, capture_output=True, check=True, timeout=600)
    stats = Counter()
    misses = Counter()
    for (kind, history, question, expected), line in zip(rows, run.stdout.splitlines(), strict=True):
        report, said, drafts = map(ast.literal_eval, line.split("\t"))
        assert not said and not drafts
        actual = report if report[0] else None
        status = "matched" if actual == expected else "wrong" if actual else "lost"
        stats[kind, status] += 1
        if status != "matched":
            misses[(kind, history[-1] if len(history)>1 else question)] += 1
    print(dict(stats))
    print(dict(misses))
    assert before == snapshot(path)
