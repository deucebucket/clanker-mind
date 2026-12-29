"""Blind holdout for explicit, first-person emotion reports in prose.

Use the same read-only CLI contract as check_report_clauses.py. The generated
sentences below are new cases; this script never feeds them back as training.
"""
from __future__ import annotations

import ast
from collections import Counter, defaultdict
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot


EMOTIONS = (
    "relieved", "grateful", "angry", "happy", "worried", "confident",
    "nervous", "proud", "afraid", "tired", "sad", "excited",
)
OTHER = (
    "My sister was frustrated.",
    "The paramedic said he felt calm.",
    "Our neighbor had been cheerful.",
    "The driver told us she felt exhausted.",
    "My cousin said, 'I am lonely.'",
    "The teacher felt pleased with the result.",
)
QUESTION = "How did I say I felt?"


def cases():
    """Yield (family, history, question, expected word/polarity/turn)."""
    for word in EMOTIONS:
        for neg in (False, True):
            state = ("not " if neg else "") + word
            target = (word, int(neg), 1)
            lines = (
                ("other_first", f"{OTHER[0]} I am {state}. The meeting ended soon after."),
                ("other_after", f"I feel {state}. {OTHER[1]} We went home."),
                ("self_quote_single", f"I told the nurse, ‘I feel {state}.’ {OTHER[2]}"),
                ("quote_variants", f"‘I am {state},’ I told my brother. {OTHER[3]}"),
                ("quoted_distractor", f"{OTHER[4]} I was {state}. {OTHER[5]}"),
                ("paragraph_turn", f"{OTHER[2]} I am {state}. {OTHER[0]}"),
            )
            for family, line in lines:
                # The paragraph_turn family puts the target on turn two to
                # distinguish an exact report from a nearby earlier report.
                if family == "paragraph_turn":
                    yield family, [OTHER[2], f"I am {state}. {OTHER[0]}"], QUESTION, (word, int(neg), 2)
                else:
                    yield family, [line], QUESTION, target

            # Explicit reversals and attributed quotations should not remain
            # as the speaker's current factual emotion report.
            yield "withdrawal", [f"I feel {state}. I take that back; I did not mean it."], QUESTION, None
            yield "withdrawal_quote", [f"I said, ‘I am {state}.’ That was only a line from the play."], QUESTION, None
            yield "third_party_quote", [f"My colleague said, ‘I am {state}.’ I listened quietly."], QUESTION, None


def score(actual, expected):
    if expected is None:
        return "correct_abstention" if actual is None else "false_attribution"
    if actual is None:
        return "missing"
    if actual == expected:
        return "correct"
    predicate_wrong = actual[0] != expected[0] or actual[1] != expected[1]
    turn_wrong = actual[2] != expected[2]
    if predicate_wrong and turn_wrong:
        return "wrong_predicate_and_turn"
    if predicate_wrong:
        return "wrong_predicate"
    if turn_wrong:
        return "wrong_turn"
    return "wrong_record"


def main():
    if len(sys.argv) < 4:
        raise SystemExit("usage: python3 tools/check_source_holdout.py BINARY FROZEN.words ENGINE_ROOT")
    before = snapshot(Path(sys.argv[2]))
    rows = list(cases())
    script = "\n\n".join("\n".join("~ " + line for line in history) + "\n" + question
                       for _, history, question, _ in rows)
    command = sys.argv[1:4] + ["roles", "reports", "--reports", "--prefer-reports", "--read-only"]
    proc = subprocess.run(command, input=script + "\n", text=True, capture_output=True,
                          check=True, timeout=600)
    totals = Counter()
    groups = defaultdict(Counter)
    for (family, _, _, expected), line in zip(rows, proc.stdout.splitlines(), strict=True):
        record, said, pool = map(ast.literal_eval, line.split("\t"))
        if said or pool:
            raise AssertionError("read-only report probe unexpectedly produced a draft")
        actual = tuple(record) if record and record[0] else None
        outcome = score(actual, expected)
        totals[outcome] += 1
        groups[family][outcome] += 1
    if before != snapshot(Path(sys.argv[2])):
        raise AssertionError("frozen source changed during read-only holdout")
    for family, outcomes in sorted(groups.items()):
        print(family, dict(sorted(outcomes.items())))
    print("total", len(rows), dict(sorted(totals.items())))


if __name__ == "__main__":
    main()
