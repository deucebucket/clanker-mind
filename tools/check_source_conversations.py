"""Replay independently authored turns, keeping all generated replies in RAM."""
import ast
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

from check_report_paths import snapshot
from check_source_holdout import score
from source_conversations import cases as development
from source_revisions_blind import cases as revisions
from source_scope_fresh import cases as fresh


def reported(text):
    # Score the final output independently of whether memory was consulted.
    words = text.strip().lower().replace("’", "'")
    m = re.fullmatch(r"you (?:said|reported|mentioned|told me) (?:that )?you (were not|weren't|were|felt) ([a-z]+)\.", words)
    return (m[2], int(m[1] in ("were not", "weren't"))) if m else None


def main():
    path = Path(sys.argv[2])
    before = snapshot(path)
    source = fresh if "--fresh" in sys.argv else revisions if "--revisions" in sys.argv else development
    if "--boundaries" in sys.argv:
        from source_gap_blind import cases as source
        from check_source_holdout import QUESTION
        rows = [(label, history, QUESTION, expected)
                for label, history, expected, _ in source()]
    else:
        rows = list(source())
    if source != development:
        assert len(rows) == 36 and sum(expected is not None for _, _, _, expected in rows) == 18
    script = "\n\n".join("\n".join([*history, question]) for _, history, question, _ in rows)
    cmd = sys.argv[1:4] + ["roles", "reports", "--reports", "--prefer-reports"]
    result = subprocess.run(cmd, input=script+"\n", text=True, capture_output=True,
                            check=True, timeout=900)
    output = iter(result.stdout.splitlines())
    counts = Counter()
    for i, (label, history, question, expected) in enumerate(rows):
        turns = [list(map(ast.literal_eval, next(output).split("\t"))) for _ in range(len(history)+1)]
        record, said, pool = turns[-1]
        status = score(record if record[0] else None, expected)
        counts[status] += 1
        claim = reported(said)
        if expected:
            counts["requested"] += 1
            match = any(reported(draft) == expected[:2] for draft in pool)
            counts["in_pool"] += match
            if status != "correct":
                counts["reader_failure"] += 1
            elif claim != expected[:2]:
                counts["matched_draft_lost" if match else "no_matching_draft"] += 1
            else:
                counts["record_and_answer_match"] += 1
            counts["answered"] += claim == expected[:2]
        counts["false_claim"] += claim is not None and (not expected or claim != expected[:2])
        counts["echo"] += said in history or said == question
        counts["generic_tough"] += "tough" in re.findall(r"[a-z]+", said.lower())
        counts["unscored_attribution"] += claim is None and bool(
            re.search(r"\byou (said|mentioned|reported|told me)\b", said.lower())
        )
        if not record[0]:
            counts["no_record"] += 1
            counts["question_without_record"] += said.strip().endswith("?")
            counts["tough_without_record"] += "tough" in re.findall(r"[a-z]+", said.lower())
        counts["turns"] += len(turns)
        print(i, label, status, record, expected, [r[1] for r in turns])
    assert next(output, None) is None
    stages = ("reader_failure", "matched_draft_lost", "no_matching_draft", "record_and_answer_match")
    assert sum(counts[s] for s in stages) == counts["requested"]
    assert before == snapshot(path)
    print(len(rows), dict(counts))


if __name__ == "__main__":
    main()
