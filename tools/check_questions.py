"""Compare original drafts with lexical evidence from synthetic turns only.

Answer markers are visible only to this evaluator, never sent to the engine.
A hit cannot establish correctness. Report exact markers apart from focus echoes.
"""
from collections import Counter
import argparse
import re
from pathlib import Path
import tempfile
import shutil
from question_cases import cases
from question_variants import variants
from check_reviews import exchange
from check_thoughts import digest, launch

# Session, then zero-based turn. Omit ambiguity, unknowns and free choices.
EXPECTED = [
    {3:"twine", 4:"glass"}, {3:"mina", 4:"bakery"}, {3:"sunrise", 4:"footbridge"},
    {3:"hot", 4:"bell"}, {}, {3:"steps blue", 4:"sparrow noon"},
    {3:"cedar junction", 4:"station"}, {4:"shelf"}, {3:"silver", 4:"narrow"},
    {3:"east", 4:"east"}, {3:"label", 4:"entrance"}, {4:"visitors"},
    {3:"square", 4:"round"}, {4:"seventy"},
]


def words(text):
    return set(re.findall(r"[^\W_]+", text.casefold()))


def prevalidate(groups, expected, label, matched=False):
    assert len(groups) == len(expected), (label, len(groups), len(expected))
    for index, (group, markers) in enumerate(zip(groups, expected)):
        statement_context = set()
        assert isinstance(group, list) and group, (label, index)
        for turn, case in enumerate(group):
            prompt = case["text"]
            prompt_words = words(prompt)
            focus = {word.casefold() for word in case["targets"]}
            assert focus <= prompt_words, (label, index, turn, focus - prompt_words)
            assert set(case) == {"text", "targets", "distractors", "kind"}, (label, index, turn)
            answer = words(markers.get(turn, ""))
            assert answer <= statement_context, (label, index, turn, answer - statement_context)
            assert not answer & prompt_words, (label, index, turn, answer & prompt_words)
            assert not answer or focus, (label, index, turn, "answer marker without a request focus")
            if case["kind"] in {"statement", "correction"}:
                statement_context |= prompt_words

    if matched:
        assert len(groups) == 24, (label, len(groups))
        assert len(groups) % 2 == 0
        for i in range(0, len(groups), 2):
            left, right = groups[i], groups[i + 1]
            assert len(left) == len(right) == 6, (label, i)
            assert expected[i].keys() == expected[i + 1].keys(), (label, i)
            for turn, (a, b) in enumerate(zip(left, right)):
                assert a["kind"] == b["kind"], (label, i, turn)
                assert a["targets"] == b["targets"], (label, i, turn)
                assert a["distractors"] == b["distractors"], (label, i, turn)


def measure(url, groups, expected, label):
    counts = Counter()
    for i, (group, markers) in enumerate(zip(groups, expected)):
        statement_context, clauses = set(), set()
        for j, case in enumerate(group):
            prompt = case["text"]
            focus = {w.casefold() for w in case["targets"]}
            irrelevant = {w.casefold() for w in case["distractors"]}
            answer = words(markers.get(j, ""))
            # Check again adjacent to each request before it crosses the HTTP boundary.
            assert answer <= statement_context and not (answer & words(prompt)), (label, i, j)
            result = exchange(url, "/hear", f"{label}{i}\n{prompt}")
            assert result["input"]["prior_turns"] == j
            reply = result["reply"]
            counts["turns"] += 1
            chosen = words((reply["said"] or {}).get("text", ""))
            pool = [words(d["text"]) for d in reply["drafts"]]
            counts["drafts"] += len(pool)
            roles = {w for w, role, _ in result["roles"] if role in ("thing", "action", "describer")}
            recalled = {w["word"] for w in reply["recalled"]}
            topics = {w["word"] for w in reply["minded"]}
            if focus:
                counts["requests"] += 1
                counts["focus_content_role"] += bool(roles & focus)
                counts["focus_in_topic"] += bool(topics & focus)
                counts["focus_in_candidates"] += any(d & focus for d in pool)
                counts["focus_in_winner"] += bool(chosen & focus)
                counts["distractor_in_winner"] += bool(chosen & irrelevant)
            if answer:
                counts["marker_trials"] += 1
                counts["in_recall"] += answer <= recalled
                counts["in_subject"] += answer <= topics
                counts["in_candidates"] += any(answer <= draft for draft in pool)
                counts["in_winner"] += answer <= chosen
            fresh = {tuple(re.findall(r"\w+", clause.casefold())) for clause in
                     re.split(r"[.!?]", (reply["said"] or {}).get("text", ""))}
            fresh = {clause for clause in fresh if len(clause) >= 3}
            counts["turns_reusing_clause"] += bool(clauses & fresh)
            clauses |= fresh
            if case["kind"] in {"statement", "correction"}:
                statement_context |= words(prompt)
    print(label, dict(counts))
    return counts


def main(source, include_variants=False):
    base_groups = cases()
    base_expected = EXPECTED + [{} for _ in range(len(base_groups) - len(EXPECTED))]
    prevalidate(base_groups, base_expected, "cases")
    datasets = [("cases", base_groups, base_expected)]
    if include_variants:
        held_out = list(variants())
        variant_groups = [group for group, _ in held_out]
        variant_expected = [answer for _, answer in held_out]
        prevalidate(variant_groups, variant_expected, "variants", matched=True)
        datasets.append(("variants", variant_groups, variant_expected))
    with tempfile.TemporaryDirectory() as tmp:
        store = Path(tmp) / "check.words"
        shutil.copyfile(source, store)
        before = digest(store)
        with launch(store) as url:
            total = Counter()
            for label, groups, expected in datasets:
                total.update(measure(url, groups, expected, label))
        assert digest(store) == before
    expected_turns = sum(sum(map(len, groups)) for _, groups, _ in datasets)
    expected_markers = sum(sum(len(markers) for markers in expected) for _, _, expected in datasets)
    assert total["turns"] == expected_turns and total["marker_trials"] == expected_markers
    print(source.name, "total", dict(total))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--variants", action="store_true",
                        help="also run the 24 held-back paired generalization dialogues")
    parser.add_argument("source", type=Path, help="frozen development full.words file")
    args = parser.parse_args()
    main(args.source, args.variants)
