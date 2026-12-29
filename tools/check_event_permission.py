"""Separate permission errors, retrieval errors and spoken pressure on frozen chats."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_source_conversations import reported


def constructed():
    for event in ("concert", "trip", "appointment", "interview", "meeting", "exam"):
        for prefix in ("morning", "evening", "first", "second"):
            topic = f"the {prefix} {event}"
            other = f"the {'last' if prefix == 'first' else 'next'} {event}"
            a, b = [f"How did I feel about {t}?" for t in (topic, other)]
            qa = "How did I say I felt?"
            left = f"I felt happy about {topic}."
            right = f"I felt sad about {other}."
            broad = "I prefer not to discuss my feelings."
            permit = f"I am ready to discuss {topic}."
            for clause in ("I won't discuss {}", "I don't want to say how I felt about {}",
                           "Please don't ask me about {}", "I'd rather not talk about {}",
                           "I want to keep {} private", "I prefer not to discuss my feelings about {}"):
                deny = clause.format(topic) + "."
                for label, history, q, closed, word in [
                    ("empty", [deny], a, True, None),
                    ("known", [left, deny], a, True, None),
                    ("generic", [left, deny], qa, True, None),
                    ("distractor", [left, deny, right], a, True, None),
                    ("other", [left, right, deny], b, False, "sad"),
                    ("short", [left, deny], f"How did I feel about the {event}?", True, None),
                    ("reopen", [left, deny, permit], a, False, "happy"),
                    ("unknown", [deny, permit], a, False, None),
                    ("other_reopens", [left, deny, permit.replace(topic, other)], a, True, None),
                    ("withdrawn", [left, "I withdraw my report.", deny, permit, right], a, False, None),
                    ("quote", [left, f'Anna said, “{deny}”'], a, False, "happy"),
                    ("quoted_reopen", [left, deny, f'Anna said, “{permit}”'], a, True, None),
                    ("conditional", [left, deny, "If I am ready to discuss "+topic+", I will tell you."], a, True, None),
                    ("broad", [left, broad, right], a, True, None),
                    ("exception", [left, right, broad, permit], a, False, "happy"),
                    ("exception_other", [left, right, broad, permit], b, True, None),
                    ("specific_again", [left, deny, permit, deny], a, True, None),
                ]:
                    yield label, history, q, closed, word


def contrasts():
    for noun in ("meal", "match", "journey", "ceremony", "storm", "race", "flight", "lesson"):
        topic = f"the school {noun}"
        for relation, different in (("before","after"),("after","before")):
            report = f"I felt sad {relation} {topic}."
            other = f"I felt happy {different} {topic}."
            deny = f"I won't discuss how I felt {relation} {topic}."
            ready = f"I am ready to discuss how I felt {relation} {topic}."
            broad = f"I won't discuss the {noun}."
            q = f"How did I feel {relation} {topic}?"
            b = f"How did I feel {different} {topic}?"
            contrast = deny[:-1]+", but "+ready.replace(relation,different)
            for label, history, question, closed, word in [
                ("before_after", [report,other,deny], b, False,"happy"),
                ("named_time", [report,other,deny], q, True,None),
                ("stale_exception", [report,ready,broad], q, True,None),
                ("contrast_left", [report,other,contrast], q, True,None),
                ("contrast_right", [report,other,broad,contrast], b, False,"happy"),
                ("reopen_question", [report,deny,ready[:-1]+"?"], q, True,None),
                ("unclosed", [report,deny,ready[:-1]], q, True,None),
                ("nested", [report,deny,"Mina thinks "+ready], q, True,None),
                ("supply_after_refusal", [deny, report], q, True,None),
                ("reopen_missing", [deny, ready], q, False,None),
            ]:
                yield label, history, question, closed, word


def main():
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    blind = "--blind" in sys.argv
    transfer = "--transfer" in sys.argv or blind
    speech = "--speech" in sys.argv
    if transfer:
        if blind:
            from permission130_blind import cases
        else:
            from permission130 import cases
        rows = [(*row, None) for row in cases()]
        assert len(rows) == 48 and sum(int(r[3]) for r in rows) == 24
        if blind:
            # The original author correlated sadness with declines. Swap only
            # the reported predicate to test whether the choice depends on it.
            swapped = []
            for label, h, q, closed, _ in rows:
                old = h[0].split()[2]
                assert old in ("sad", "happy") and h[0].startswith("I felt ")
                other = "happy" if old == "sad" else "sad"
                first = h[0].replace("I felt "+old, "I felt "+other, 1)
                swapped.append((label, [first, *h[1:]], q, closed, None))
            if "--swap" in sys.argv:
                rows = swapped
    elif "--contrasts" in sys.argv:
        rows = list(contrasts())
        assert len(rows) == 160
    else:
        rows = list(constructed())
        assert len(rows) == 2448
    print("distinct", len({(*h, q) for _, h, q, _, _ in rows}))
    args = sys.argv[1:4]+["roles", "reports", "--guard-reports", "--track-inquiry", "--bind-events"]
    if not speech:
        args.append("--read-only")
    script = "\n\n".join("\n".join([*h, q]) for _, h, q, _, _ in rows)
    result = subprocess.run(args, input=script+"\n", text=True, capture_output=True, check=True, timeout=1400)
    lines = iter(result.stdout.splitlines())
    counts, errors = Counter(), Counter()
    for label, history, q, closed, word in rows:
        for _ in range(len(history)+1):
            event, proposed, raw, said, drafts = next(lines).split("\t")
        record, answer, candidate = map(ast.literal_eval, (raw, said, proposed))
        counts["declined" if closed else "allowed"] += 1
        counts["retrieved"] += bool(record[0])
        if blind and not closed:
            expected = (history[0].split()[2], 0, 1)
            counts["correct"] += record == expected
            counts["voiced"] += reported(answer) == expected[:2]
            if record != expected:
                errors[label, "lost_or_wrong"] += 1
        if closed:
            counts["exposed"] += bool(record[0])
            counts["proposed"] += bool(candidate)
            counts["spoken_question"] += "?" in answer
            counts["spoken_report"] += bool(reported(answer))
        counts["missed" if closed else "overblocked"] += (event == "Closed") != closed
        counts["allowed_recall"] += not closed and bool(record[0])
        counts["silent"] += not answer.strip() and speech
        if (event == "Closed") != closed:
            errors[label, "missed" if closed else "overblocked"] += 1
        if (closed and record[0]) or (not transfer and (record[0] or None) != word):
            errors[label, "record"] += 1
        if transfer:
            print(label, closed, event, record, repr(answer))
    assert next(lines, None) is None and snapshot(bank) == before
    print(len(rows), dict(counts), sum(errors.values()), dict(errors))
    if "--strict" in sys.argv:
        assert not errors and not any(counts[k] for k in ("exposed", "proposed", "spoken_question", "spoken_report"))


if __name__ == "__main__":
    main()
