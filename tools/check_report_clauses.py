"""Score speaker, polarity and provenance across combinations of clauses.

The held-out retrieval question only checks for an explicit report. A different
event in the question has no support from a bare state. Never train the probes.
"""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot


def cases():
    for word in ("relieved", "grateful", "angry", "happy", "worried", "confident",
                 "nervous", "proud", "afraid", "tired", "sad", "excited"):
        for neg in (False, True):
            state = ("not " if neg else "") + word
            single = f"I am {state}."
            other = "My sister is frustrated."
            old = "I feel lonely."
            target = (word, int(neg), 1)
            q = "How did I say I felt?"
            for label, line in (
                ("single", single), ("past", f"I was {state}."),
                ("before", single+" "+other), ("after", other+" "+single),
                ("question", single+" What should we try next?"),
                ("contrast", f"I'm {state}, but the pictures look green."),
                ("sandwich", f"The shutter works. I'm {state}, but every photo looks green. Can you help?"),
                ("correction", f"No, I was {state}. My sister was frustrated. We are different people."),
            ):
                yield label, [line], q, target
            for label, line in (
                ("quotation", f'My sister said, "{single}"'),
                ("conditional", f"If I am {state}, do I have to stay?"),
                ("retraction", single+" I was only joking."),
                ("withdrawal", single+" Scratch that. Did you hear me?"),
                ("contrast_denial", single+" That was a lie."),
                ("question_only", f"But am I {state}?"),
                ("embedded", f"The note said I was {state}."),
            ):
                yield label, [line], q, None
            yield "event", [single], "How did I say I felt when my car broke down?", None
            yield "newer", [old, single+" "+other], q, (word, int(neg), 2)
            yield "stale", [old, single+" What would you do?"], q, (word, int(neg), 2)
            yield "update", [old, single+" I take that back."], q, None
            yield "distractor", [single, other, "The lights are out."], q, target


def challenges():
    q = "How did I tell you I felt?"
    for word in ("calm", "hopeful", "peaceful", "upset", "relaxed", "ashamed"):
        for neg in (False, True):
            report = f"I felt {'not ' if neg else ''}{word}."
            expected = word, int(neg), 1
            for name, text in (
                ("quoted", f"The card read: ‘Look. {report} Keep going.’"),
                ("read_aloud", f"Here is the line I read aloud. {report}"),
                ("hypothesis", f"Imagine this. {report}"),
                ("correction", f"{report} No, that was my neighbor."),
                ("revocation", f"{report} I was only pretending. Is that clear?"),
                ("third_party", f"My boss said that {report} Do you agree?"),
                ("condition", f"I would have said {report} Is that fair?"),
                ("uncertain", f"{report} Or maybe I didn't."),
            ):
                yield name, [text], q, None
            for name, text in (
                ("framing", f"The race ended. {report} My coach went home."),
                ("distraction", f"{report} My friend was crying. Were you there?"),
                ("two_people", f"{report[:-1]}, but our cousins were tired."),
                ("later_question", f"{report} Did I mention my dog?"),
            ):
                yield name, [text], q, expected


def transfer():
    # New contexts after development. Separate false attributions from abstentions.
    q = "How did I report that I felt?"
    for word in ("anxious", "joyful", "scared", "confused", "surprised", "hopeful"):
        for neg in (False, True):
            value = ("not " if neg else "") + word
            report = f"I was {value}."
            first = word, int(neg), 1
            for label, line in (
                ("explicit", f"The match is over! {report} Did the others leave?"),
                ("contrast", f"I felt {value}, but the children watched quietly."),
                ("subordinate", f"When the music stopped, I felt {value}."),
                ("quoted_other", f'My uncle said "I am exhausted." {report}'),
                ("new_source", f"We had to move. {report} My partner was sad."),
            ):
                yield label, [line], q, first
            for label, line in (
                ("fiction", f"Let us make up a story. {report}"),
                ("reading", f"The next sentence is from a novel. {report}"),
                ("speaker_change", f"Here is what the driver told me. {report}"),
                ("hypothetical", f"Suppose things had gone differently. {report}"),
                ("denied", f"{report} Actually, I never felt that way."),
                ("speculation", f"Would I have felt {value} if we had stayed?"),
                ("attribution", f"It was my brother who said that I felt {value}."),
                ("recanted", f"{report} I retract that. Can we move on?"),
            ):
                yield label, [line], q, None


def main():
    before = snapshot(Path(sys.argv[2]))
    probes = transfer if "--transfer" in sys.argv else challenges if "--challenge" in sys.argv else cases
    rows = list(probes())
    script = "\n\n".join("\n".join(["~ "+s for s in h]+[q]) for _, h, q, _ in rows)
    cmd = sys.argv[1:4]+["roles", "reports", "--reports", "--prefer-reports", "--read-only"]
    proc = subprocess.run(cmd, input=script+"\n", text=True, capture_output=True, check=True, timeout=600)
    totals = Counter()
    groups = {}
    for (label, _, _, expected), line in zip(rows, proc.stdout.splitlines(), strict=True):
        record, said, pool = map(ast.literal_eval, line.split("\t"))
        assert not said and not pool
        actual = record if record[0] else None
        outcome = "correct" if actual == expected else "wrong" if actual else "missing"
        totals[outcome] += 1
        groups.setdefault(label, Counter())[outcome] += 1
    assert before == snapshot(Path(sys.argv[2]))
    for label, stats in groups.items():
        print(label, dict(stats))
    print(len(rows), dict(totals))
    if "--strict" in sys.argv:
        assert not totals["wrong"] and not totals["missing"]


if __name__ == "__main__":
    main()
