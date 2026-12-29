"""Frozen unanswered requests. Only authored user observations can supply a role."""
import ast
from collections import Counter
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from check_report_paths import snapshot
from check_recall_questions import requests, direct_clause
from source_gap_blind import cases as independent
from check_source_holdout import QUESTION
from check_source_conversations import reported


def cases():
    for n, q in enumerate(requests()):
        past = " felt?" in q or " was feeling?" in q
        word = ("happy", "sad", "angry", "worried")[n % 4]
        other = "My sister felt anxious."
        refusal = "I do not want to discuss my feelings."
        present = f"I feel {word}."
        old = f"I felt {word}."
        match, opposite = (old, present) if past else (present, old)
        yield "repeat", [q, q, other, match, q], "Open Waiting Waiting Supplied Known", word
        yield "expire", [q, other, other, other, match, q], "Open Waiting Waiting Waiting Expired Known", word
        yield "renew", [q]*5, "Open Waiting Waiting Waiting Open", None
        yield "tense", [q, opposite, q, match, q], "Open TimeConflict TimeConflict Supplied Known", word
        yield "refuse", [q, refusal, other, q, match, q], "Open Closed Closed Closed Idle Known", word
        yield "withdraw", [match, q, "I withdraw my report.", q, match, q], "Idle Known Closed Closed Idle Known", word
        yield "other", [other, q, other, match, q], "Idle Open Waiting Supplied Known", word
        yield "correction", [q, match, "I retract my report.", q], "Open Supplied Closed Closed", None
        yield "unread", ["I feel flornix.", q], "Idle Unparsed", None
        yield "change", [q, "How did I say I feel?" if past else QUESTION, opposite], "Open Open Supplied", None


def main():
    bank = Path(sys.argv[2])
    before = snapshot(bank)
    exam = "--speech" in sys.argv
    groups = list(cases())
    if exam:
        groups = [(label, history + [QUESTION], allowed, expected)
                  for label, history, expected, allowed in independent()]
    script = "\n\n".join("\n".join(h) for _, h, _, _ in groups) + "\n"
    def run(track, env):
        cmd = sys.argv[1:4] + ["roles", "reports", "--guard-reports"]
        if track:
            cmd.append("--track-inquiry")
        if not exam:
            cmd.append("--read-only")
        proc = subprocess.run(cmd, input=script, text=True, capture_output=True, timeout=1200,
                              env=env, check=True)
        return iter(proc.stdout.splitlines())
    with tempfile.NamedTemporaryFile(mode="w") as school:
        for actor, obj in (("Tara", "breeze"), ("Aiden", "warmth")):
            print(f"{actor} did feel the {obj}.\t{actor} felt the {obj}.", file=school)
        school.flush()
        env = dict(os.environ, CLANKER_REVIEWED_FORMS=school.name)
        output = run(True, env)
        plain = run(False, env) if exam else None
    stats = Counter()
    errors = Counter()
    for label, history, expected, target in groups:
        events = []
        for turn, text in enumerate(history, 1):
            event, question, remainder = next(output).split("\t", 2)
            events.append(event)
            candidate = ast.literal_eval(question)
            record, said, pool = map(ast.literal_eval, remainder.split("\t"))
            if plain is not None:
                assert next(plain) == remainder, (label, turn)
            stats["turns"] += 1
            stats[event] += 1
            if candidate:
                assert event == "Open" and not record[0]
                stats["candidate"] += 1
                past = " felt?" in text or " was feeling?" in text
                if not direct_clause(candidate, past):
                    errors["shape"] += 1
                if exam:
                    stats["same_as_reply"] += candidate == said
                    stats["in_ordinary_pool"] += candidate in pool
                    stats["same_word_count"] += len(candidate.split()) == len(said.split())
                stats["unsupported"] += not candidate.endswith("?")
                stats["user_echo"] += candidate.lower() in [u.lower() for u in history[:turn]]
        if exam:
            stats["permitted" if expected else "unwanted", bool(candidate)] += 1
            answer = reported(said)
            if target:
                stats["record_match"] += record == target
                stats["answer_match"] += answer == target[:2]
            stats["wrong_answer"] += answer is not None and (not target or answer != target[:2])
            stats["tough"] += "tough" in said.lower()
            if candidate and not expected:
                print(label, event, said, candidate)
        else:
            if events != expected.split():
                errors[label, " ".join(events)] += 1
            if target and (record[0] != target or record[2] != len(history)-1):
                errors[label, "source"] += 1
    assert next(output, None) is None and snapshot(bank) == before
    assert plain is None or next(plain, None) is None
    print(len(groups), dict(stats), dict(errors))
    if "--strict" in sys.argv:
        assert not errors and stats["user_echo"] == stats["unsupported"] == 0
        if exam:
            assert stats["wrong_answer"] == 0 and stats["answer_match"] >= 12
            assert stats["record_match"] >= 16 and stats["unwanted", True] <= 2
            assert stats["permitted", True] >= 12 and stats["turns"] == 77
        else:
            assert stats["Open"] == 480 and stats["Supplied"] == 240
            assert stats["candidate"] == 372 and stats["TimeConflict"] == 96


if __name__ == "__main__":
    main()
