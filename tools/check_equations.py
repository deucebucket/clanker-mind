#!/usr/bin/env python3
"""Held-out synthetic contrast harness for the equation lab executable.

Usage: python3 tools/check_equations.py <lab-binary> <frozen.words>

One process handles the whole suite. A reset marker separates cases: only each
case's listed, closed simple statements train its query. No test sentence is
ever used as training. The harness reports outcomes without requiring a score.
"""

from __future__ import annotations

import argparse
import json
import subprocess
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path


Frame = tuple[str, str, str]


@dataclass(frozen=True)
class Case:
    family: str
    name: str
    training: tuple[str, ...]
    query: str
    expected: tuple[Frame, ...] = ()
    control: bool = False
    diagnostic: bool = False


def frames(*values: Frame) -> tuple[Frame, ...]:
    return tuple(sorted(values))


CASES = [
    Case("generalization", "withheld single subject", ("I repaired the clock.",),
         "Mira repaired the clock.", frames(("mira", "repaired", "clock"))),
    Case("valency", "intransitive stays objectless", ("I slept.",),
         "Mira slept.", frames(("mira", "slept", ""))),
    Case("valency", "transitive object retained", ("I repaired the clock.",),
         "Mira repaired the clock.", frames(("mira", "repaired", "clock"))),
    Case("coordination", "dual subject shares action", ("I repaired the clock.",),
         "Mira and Luca repaired the clock.", frames(
             ("mira", "repaired", "clock"), ("luca", "repaired", "clock"))),
    Case("coordination", "independent clauses", (
         "I repaired the clock.", "They polished a table."),
         "Mira repaired the clock, and Luca polished the table.", frames(
             ("mira", "repaired", "clock"), ("luca", "polished", "table"))),
    Case("coordination", "shared subject coordinated predicates", (
         "I repaired the clock.", "I polished the table."),
         "Mira repaired and polished the clock.", frames(
             ("mira", "repaired", "clock"), ("mira", "polished", "clock"))),
    Case("coordination", "shared double object noun phrase", ("I repaired a chair.",),
         "Mira repaired the chair and the table.", frames(
             ("mira", "repaired", "chair"), ("mira", "repaired", "table"))),
    Case("roles", "role reversal", ("I repaired the clock.",),
         "The clock repaired Mira.", frames(("clock", "repaired", "mira"))),
    Case("roles", "embedded clause subject binding", ("I repaired the clock.",),
         "Mira told Luca that Luca repaired the clock.", frames(("luca", "repaired", "clock"))),
    Case("coordination", "three coordinated subjects", ("I repaired the clock.",),
         "Mira, Luca, and Niko repaired the clock.", frames(
             ("mira", "repaired", "clock"), ("luca", "repaired", "clock"),
             ("niko", "repaired", "clock"))),
    Case("complexity", "long sentence with independent clauses", (
         "I repaired the clock.", "They polished a table.", "I measured a cabinet."),
         "Mira carefully repaired the old brass clock, Luca polished the table, "
         "and Niko measured the narrow cabinet.", frames(
             ("mira", "repaired", "clock"), ("luca", "polished", "table"),
             ("niko", "measured", "cabinet"))),
    Case("complexity", "article and modifiers", ("I repaired a clock.",),
         "Mira repaired a very old brass clock.", frames(("mira", "repaired", "clock"))),
    Case("punctuation", "terminal question mark", ("I repaired the clock.",),
         "Mira repaired the clock?", diagnostic=True),
    Case("punctuation", "terminal exclamation", ("I repaired the clock.",),
         "Mira repaired the clock!", frames(("mira", "repaired", "clock"))),
    Case("negative", "explicit negation", ("I repaired the clock.",),
         "Mira did not repair the clock.", control=True),
    Case("negative", "negative adverb", ("I repaired the clock.",),
         "Mira never repaired the clock.", control=True),
    Case("unknown", "unseen verb", ("I repaired the clock.",),
         "Mira varnished the cabinet.", control=True),
    Case("ambiguous", "incomplete coordination", ("I repaired the clock.",),
         "Mira repaired the clock and Luca.", diagnostic=True),
    Case("diagnostic", "transitive verb without object", ("I repaired the clock.",),
         "Mira repaired.", control=True),
    Case("open", "missing terminal punctuation", ("I repaired the clock.",),
         "Mira repaired the clock", control=True),
    Case("open", "truncated shared subject", ("I repaired the clock.",),
         "Mira and Luca repaired", control=True),
    Case("open", "truncated object phrase", ("I repaired the clock.",),
         "Mira repaired the", control=True),
    Case("control", "unrelated complete statement", ("I repaired the clock.",),
         "Mira admired the garden.", control=True),
]


def matrix_cases() -> list[Case]:
    names = ("Mira", "Luca", "Niko", "Ava", "Omar", "Tessa", "Ravi", "Uma")
    objects = ("clock", "table", "cabinet", "vase", "lantern", "basket", "mirror", "engine")
    actions = ("repaired", "polished")
    training = ("I repaired the wheel.", "They polished the spoon.")
    result = []
    for verb in actions:
        for subject in names:
            for obj in objects:
                result.append(Case(
                    "matrix/generalization", f"{subject} {verb} {obj}", training,
                    f"{subject} {verb} the {obj}.",
                    frames((subject.lower(), verb, obj)),
                ))
                result.append(Case(
                    "matrix/reversed_roles", f"{obj} {verb} {subject}", training,
                    f"The {obj} {verb} {subject}.",
                    frames((obj, verb, subject.lower())),
                ))
    for left_index, left_subject in enumerate(names):
        for right_index, left_object in enumerate(objects):
            right_subject = names[(left_index + 1) % len(names)]
            right_object = objects[(right_index + 3) % len(objects)]
            result.append(Case(
                "matrix/independent_actions",
                f"{left_subject} repaired {left_object}; {right_subject} polished {right_object}",
                training,
                f"{left_subject} repaired the {left_object}, and "
                f"{right_subject} polished the {right_object}.",
                frames((left_subject.lower(), "repaired", left_object),
                       (right_subject.lower(), "polished", right_object)),
            ))
    return result


def normalize_frames(value: object) -> tuple[Frame, ...]:
    if not isinstance(value, list):
        raise ValueError(f"frames must be a JSON array, got {value!r}")
    normalized: list[Frame] = []
    for row in value:
        if not isinstance(row, list) or len(row) != 3:
            raise ValueError(f"frame must have actor, verb, object: {row!r}")
        if not all(isinstance(part, str) for part in row):
            raise ValueError(f"frame terms must be strings: {row!r}")
        normalized.append(tuple(part.lower() for part in row))  # type: ignore[arg-type]
    return tuple(sorted(normalized))


def run_cases(binary: Path, frozen: Path, cases: list[Case]) -> list[dict]:
    lines = []
    for case in cases:
        lines.extend(f"+ {line}" for line in case.training)
        lines.extend((f"? {case.query}", "="))
    proc = subprocess.run(
        [str(binary), str(frozen)],
        input="\n".join(lines) + "\n",
        text=True,
        capture_output=True,
        check=False,
        timeout=30,
    )
    if proc.returncode:
        raise RuntimeError(f"executable exited {proc.returncode}: {proc.stderr.strip()}")
    output = [line for line in proc.stdout.splitlines() if line.strip()]
    if len(output) != len(cases):
        raise ValueError(
            f"expected {len(cases)} JSON output lines, got {len(output)}; "
            f"stdout={proc.stdout!r}, stderr={proc.stderr!r}"
        )
    results = []
    for case, line in zip(cases, output):
        result = json.loads(line)
        if not isinstance(result, dict):
            raise ValueError(f"{case.name}: expected a JSON object, got {result!r}")
        status = result.get("status")
        if status not in {"complete", "ambiguous", "open", "unsupported", "held"}:
            raise ValueError(f"{case.name}: unrecognized status {status!r}")
        results.append({"status": status, "actual": normalize_frames(result.get("frames")),
                        "raw": result})
    return results


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("frozen_words", type=Path)
    args = parser.parse_args()
    binary = args.binary.resolve()
    frozen = args.frozen_words.resolve()
    if not binary.is_file() or not frozen.is_file():
        parser.error("binary and frozen.words must both be files")

    cases = [*CASES, *matrix_cases()]
    results = run_cases(binary, frozen, cases)
    rows = []
    for case, result in zip(cases, results):
        expected = case.expected
        actual = result["actual"]
        rows.append((case, result, expected))

    print("family cases positive exact frame_precision frame_recall control_cases controls_with_frames")
    grouped: dict[str, list[tuple[Case, dict, tuple[Frame, ...]]]] = defaultdict(list)
    for row in rows:
        grouped[row[0].family].append(row)
    for family, family_rows in sorted(grouped.items()):
        positives = [(case, result, expected) for case, result, expected in family_rows
                     if expected and not case.diagnostic]
        tp = sum(sum((Counter(result["actual"]) & Counter(expected)).values())
                 for _, result, expected in positives)
        predicted = sum(len(result["actual"]) for _, result, _ in positives)
        wanted = sum(len(expected) for _, _, expected in positives)
        exact = sum(result["actual"] == expected for _, result, expected in positives)
        controls = [(case, result) for case, result, _ in family_rows if case.control]
        contaminated = sum(bool(result["actual"]) for _, result in controls)
        precision = f"{tp / predicted:.3f}" if predicted else "n/a"
        recall = f"{tp / wanted:.3f}" if wanted else "n/a"
        print(f"{family} {len(family_rows)} {len(positives)} {exact}/{len(positives)} "
              f"{precision} {recall} {len(controls)} {contaminated}")

    status_counts = Counter(result["status"] for _, result, _ in rows)
    positive_fp = sum(
        sum((Counter(result["actual"]) - Counter(expected)).values())
        for case, result, expected in rows if not case.control and not case.diagnostic
    )
    control_frames = sum(len(result["actual"]) for case, result, _ in rows if case.control)
    all_tp = sum(
        sum((Counter(result["actual"]) & Counter(expected)).values())
        for case, result, expected in rows if expected and not case.diagnostic
    )
    all_predicted = sum(len(result["actual"]) for case, result, _ in rows
                        if not case.diagnostic)
    all_wanted = sum(len(expected) for case, _, expected in rows if not case.diagnostic)
    role_counts = {}
    for index, role in enumerate(("actor", "verb", "object")):
        matched = predicted_terms = expected_terms = 0
        for case, result, expected in rows:
            if not expected or case.diagnostic:
                continue
            actual_role = Counter(frame[index] for frame in result["actual"])
            expected_role = Counter(frame[index] for frame in expected)
            matched += sum((actual_role & expected_role).values())
            predicted_terms += sum(actual_role.values())
            expected_terms += sum(expected_role.values())
        role_counts[role] = {
            "precision": matched / predicted_terms if predicted_terms else None,
            "recall": matched / expected_terms if expected_terms else None,
            "expected_terms": expected_terms,
            "predicted_terms": predicted_terms,
        }
    print("status_counts", json.dumps(dict(sorted(status_counts.items())), sort_keys=True))
    print("overall", json.dumps({
        "positive_frame_precision": all_tp / all_predicted if all_predicted else None,
        "positive_frame_recall": all_tp / all_wanted if all_wanted else None,
        "extra_frames_on_positive_cases": positive_fp,
        "frames_on_controls": control_frames,
        "frames_on_diagnostics": sum(len(result["actual"]) for case, result, _ in rows
                                      if case.diagnostic),
        "positive_cases": sum(bool(expected) for _, _, expected in rows),
        "control_cases": sum(case.control for case, _, _ in rows),
        "diagnostic_cases": sum(case.diagnostic for case, _, _ in rows),
        "role_coverage": role_counts,
    }, sort_keys=True))
    print("case status exact expected actual")
    for case, result, expected in rows:
        exact = "n/a" if case.control or case.diagnostic else str(result["actual"] == expected).lower()
        print(f"{case.family}/{case.name} {result['status']} {exact} "
              f"{json.dumps(expected)} {json.dumps(result['actual'])}")
    failures = [
        (case, result, expected)
        for case, result, expected in rows
        if (not case.control and not case.diagnostic and result["actual"] != expected)
        or (case.control and result["actual"])
    ]
    print("failure_examples", json.dumps([
        {"case": f"{case.family}/{case.name}", "query": case.query,
         "status": result["status"], "expected": expected,
         "actual": result["actual"]}
        for case, result, expected in failures[:12]
    ], ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
