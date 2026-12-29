"""Unconstrained dialogue after a correction, with no generated training examples."""
from collections import Counter
import sys
from pathlib import Path

from check_report_dialogue import talk, snapshot


def conversations():
    situations = (
        ("The delivery is here.", "My housemate is tired.", "The hallway is full of boxes."),
        ("My train arrived.", "My cousin was scared.", "Our tickets are on the table."),
        ("The concert ended.", "Our drummer is anxious.", "We packed away the microphones."),
        ("Our team finished the race.", "The coach was angry.", "The stands are empty."),
    )
    for i, word in enumerate(("peaceful", "calm", "excited", "hopeful", "lonely", "afraid",
                              "surprised", "embarrassed", "joyful", "relieved", "ashamed", "proud")):
        for neg in (False, True):
            intro, other, topic = situations[(i + neg) % len(situations)]
            sign = "not " if neg else ""
            for changed in (False, True):
                source = f"I felt {sign}{word}."
                history = (["I am worried.", "Actually, "+source+" "+other, topic] if changed
                           else [intro+" "+source+" What do you think?", topic, other])
                yield (word, neg, 2 if changed else 1), history + ["How did I mention I was feeling?"]


def evaluate(args):
    before = snapshot(Path(args[1]))
    rows = list(conversations())
    ordinary = talk(args, rows, [])
    preferred = talk(args, rows, ["--prefer-reports"])
    counts = Counter()
    for (wanted, history), old, new in zip(rows, ordinary, preferred, strict=True):
        assert [r[1] for r in old[:3]] == [r[1] for r in new[:3]]
        record, said, drafts = new[-1]
        if record[0]:
            assert record == wanted, (wanted, record)
        word, neg, turn = wanted

        def aligned(text):
            terms = text.lower().replace("’", "'").rstrip(".").split()
            return bool(terms and terms[-1] == word and terms.count("you") == 2
                        and (("not" in terms or "weren't" in terms) == neg)
                        and any(t in terms for t in ("said", "mentioned", "reported", "told")))

        counts.update(total=1, bound=int(bool(record[0])), available=int(any(map(aligned, drafts))),
                      earlier=int(aligned(old[-1][1])), won=int(aligned(said)),
                      copied=int(said in history), denied=int(neg and aligned(said)),
                      revised=int(turn == 2 and aligned(said)))
        print(wanted, record, said)
    assert before == snapshot(Path(args[1]))
    print(dict(counts))


if __name__ == "__main__":
    evaluate(sys.argv[1:4])
