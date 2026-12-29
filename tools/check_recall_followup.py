"""Separate absent and withdrawn evidence from later speaker observations.

Probe only. No generated word is fed back and no synthetic user reaction
is credited to any proposed question.
"""
import ast
import os
import tempfile
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot
from check_source_holdout import EMOTIONS, QUESTION


def scenarios():
    for i, original in enumerate(EMOTIONS):
        replacement = EMOTIONS[(i + 1) % len(EMOTIONS)]
        first = f"I felt {original}."
        other = f"My friend felt {replacement}."
        newer = f"I felt {replacement}."
        for label, initial, known, later, resolved in (
            ("empty", [], False, [newer], True),
            ("other", [other], False, [first], True),
            ("withdrawn", [first, "I take that back."], False, [other], False),
            ("uncertain", [first, "I doubt what I said."], False, [other], False),
            ("reinstated", [first, "I take that back."], False, [newer], True),
            ("known", [first], True, [other], True),
            ("revoked_later", [first], True, ["I take that back."], False),
            ("explicit_revocation", [first], True, ["I withdraw my report."], False),
            ("other_object", [first], True, ["I take back my coat."], True),
            ("refusal", ["I would rather not talk about it."], False, [other], False),
        ):
            yield label, initial, known, later, resolved


def main():
    before = snapshot(Path(sys.argv[2]))
    rows = list(scenarios())
    def group(initial, later):
        return "\n".join([*("~ " + s for s in initial), QUESTION,
                          *("~ " + s for s in later), QUESTION])
    script = "\n\n".join(group(initial, later) for _, initial, _, later, _ in rows)
    cmd = sys.argv[1:4] + ["roles", "reports", "--prefer-reports", "--read-only", "--inspect-gaps", "--focus"]
    with tempfile.NamedTemporaryFile(mode="w") as lessons:
        for actor, obj in (("Tara", "breeze"), ("Aiden", "warmth")):
            print(f"{actor} did feel the {obj}.\t{actor} felt the {obj}.", file=lessons)
        lessons.flush()
        output = subprocess.run(cmd, input=script+"\n", capture_output=True, text=True,
                                env=dict(os.environ, CLANKER_REVIEWED_FORMS=lessons.name),
                                timeout=900, check=True)
    lines = iter(output.stdout.splitlines())
    counts = Counter()
    for label, _, known, _, resolved in rows:
        for when, expected in (("before", known), ("after", resolved)):
            record, _, paths = map(ast.literal_eval, next(lines).split("\t"))
            assert not (record and paths)
            counts[label, when, "expected" if record == expected else "mismatch",
                   "candidate" if paths else "none"] += 1
    assert next(lines, None) is None and snapshot(Path(sys.argv[2])) == before
    print(len(rows), dict(counts))


if __name__ == "__main__":
    main()
