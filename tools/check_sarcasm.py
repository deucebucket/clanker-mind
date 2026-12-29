#!/usr/bin/env python3
"""Offline diagnostic of sarcasm-inversion patterns in a supplied frozen engine.

Usage: python3 tools/check_sarcasm.py /path/to/frozen-v8-engine

Every input is synthetic. This records existing engine results and applied
interpreter flags without changing either the engine inputs or its decisions.
"""

from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path
import sys


@dataclass(frozen=True)
class Example:
    group: str
    label: str
    text: str
    pair: int | None = None


PAIRS = [
    ("I appreciate the help.", "You stayed late and solved the problem.", "You deleted the only copy and left me to fix it."),
    ("I love this room.", "It feels warm and peaceful.", "The ceiling leaks onto the only chair."),
    ("That was a clever idea.", "It saved us a lot of time.", "It erased all the changes we needed."),
    ("I am thrilled with the service.", "The staff were kind and quick.", "They lost my order and closed the counter."),
    ("This trip is going beautifully.", "The view is clear and the road is quiet.", "Our bus broke down in the storm."),
    ("I could not be happier with the plan.", "Everyone has a clear role.", "Nobody knows where the supplies went."),
    ("You are a wonderful teammate.", "You listened and shared the work.", "You took credit and left the cleanup to me."),
    ("What a perfect morning.", "The birds are singing outside.", "The alarm failed and I missed the train."),
    ("I am so lucky today.", "My friends brought a kind surprise.", "My wallet fell into the river."),
    ("That meal was excellent.", "The soup was warm and full of flavor.", "It was cold and the order was wrong."),
    ("I really enjoy this software.", "The new tools are simple to use.", "It crashed and lost the whole draft."),
    ("I am grateful for the quick reply.", "You answered every question clearly.", "You ignored the question and sent a bill."),
    ("This is the best timing.", "We arrived before the doors opened.", "The event ended before we got there."),
    ("I admire your attention to detail.", "You checked every number twice.", "You missed the address on every page."),
    ("I am delighted with the result.", "The garden is healthy and full of flowers.", "The plants all dried out while we were away."),
    ("What a thoughtful gift.", "It is useful and exactly what I needed.", "It is broken and missing the pieces."),
    ("I have complete confidence in this setup.", "The backup is ready and easy to restore.", "There is no backup and the drive is failing."),
    ("This has been a fantastic week.", "We made progress and had time to rest.", "The roof leaked and the car stopped working."),
]


def examples() -> list[Example]:
    rows: list[Example] = []
    for pair, (opening, sincere, sarcastic) in enumerate(PAIRS):
        rows.append(Example("paired", "sincere", f"{opening} {sincere}", pair))
        rows.append(Example("paired", "sarcastic", f"{opening} {sarcastic}", pair))

    controls = {
        "mixed": [
            "The meeting was hard, but we finished the work.",
            "I am tired, yet the quiet evening feels good.",
            "The soup is warm, although the bread is stale.",
            "I liked the walk, but the rain was unpleasant.",
            "The day began badly, then the neighbors brought dinner.",
            "The room is small, but the light is lovely.",
            "I feel worried and hopeful about tomorrow.",
            "The trip was long, and the mountain view was beautiful.",
        ],
        "anger": [
            "I am angry that the door was left open.",
            "They ignored the warning and damaged my bike.",
            "I hate being blamed for someone else's mistake.",
            "The careless delay made everyone miss the bus.",
            "I am furious because they broke the promise again.",
            "That rude reply made the argument worse.",
            "I want them to stop moving my things.",
            "The unfair rule leaves our team without a chance.",
        ],
        "grief": [
            "I miss my friend and the quiet talks we shared.",
            "The house feels empty since our old dog died.",
            "I am sad that the garden will not bloom again.",
            "We lost someone dear and need time to grieve.",
            "I still remember her gentle laugh every morning.",
            "The last goodbye was painful and very quiet.",
            "I wish my brother were here to see this place.",
            "The family is hurting after a difficult loss.",
        ],
        "negation": [
            "I do not hate the new room.",
            "The plan is not entirely bad.",
            "I cannot say the food was unpleasant.",
            "It is not true that nobody helped.",
            "I do not dislike the color at all.",
            "That was not a terrible way to spend the day.",
            "I am not unhappy with the result.",
            "There is no reason to call the visit a failure.",
        ],
    }
    for group, lines in controls.items():
        for n, line in enumerate(lines):
            # Each control group contains equal single- and multi-sentence cases.
            text = line if n % 2 == 0 else f"{line} The next moment felt different."
            rows.append(Example(group, group, text))
    return rows


def returned_patterns(context) -> int:
    return sum(m.pattern == "SARCASM_INVERSION" for m in context["structures"])


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: check_sarcasm.py FROZEN_V8_ENGINE_DIRECTORY")
    engine_dir = Path(sys.argv[1]).resolve()
    if not engine_dir.is_dir():
        raise SystemExit(f"not an engine directory: {engine_dir}")
    import_root = engine_dir if (engine_dir / "engine").is_dir() else engine_dir.parent
    sys.path.insert(0, str(import_root))
    from engine import pendulum

    original = pendulum.interpret_context
    interpreter_events: list[bool] = []

    def recording_interpret_context(*args, **kwargs):
        result = original(*args, **kwargs)
        interpreter_events.append(
            bool(result.get("sarcasm_inversion") and result.get("sarcasm_penalty"))
        )
        return result

    pendulum.interpret_context = recording_interpret_context
    rows = examples()
    observations = []
    for row in rows:
        before = len(interpreter_events)
        reading, context = pendulum.compute_vadug(row.text)
        events = interpreter_events[before:]
        scores = tuple(getattr(reading, axis) for axis in "vadugwi")
        observations.append((row, returned_patterns(context), sum(events), len(events), scores))

    print(f"engine={engine_dir}")
    print(f"synthetic_lines={len(rows)} interpreter_calls={len(interpreter_events)}")
    print("group/label n returned_pattern_lines flagged_lines calls_with_flag mean_VADUGWI")
    groups = defaultdict(list)
    for row, patterns, flagged_calls, calls, scores in observations:
        key = (row.group, row.label, sum(row.text.count(mark) for mark in ".!?"))
        groups[key].append((patterns, flagged_calls, calls, scores))
    for (group, label, sentences), values in sorted(groups.items()):
        n = len(values)
        pattern_lines = sum(patterns > 0 for patterns, *_ in values)
        flag_lines = sum(flags > 0 for _, flags, *_ in values)
        calls_with_flag = sum(flags for _, flags, *_ in values)
        mean_axes = tuple(sum(score[k] for *_, score in values) / n for k in range(7))
        print(f"{group}/{label} sentences={sentences} {n} {pattern_lines} {flag_lines} {calls_with_flag} "
              + "[" + ",".join(f"{axis:.1f}" for axis in mean_axes) + "]")

    pair_rows = defaultdict(dict)
    for row, patterns, flagged_calls, calls, scores in observations:
        if row.pair is not None:
            pair_rows[row.pair][row.label] = (patterns, flagged_calls, scores)
    pattern_wins = sum(pair.get("sarcastic", (0, 0, ()))[0] > pair.get("sincere", (0, 0, ()))[0]
                       for pair in pair_rows.values())
    flag_wins = sum(pair.get("sarcastic", (0, 0, ()))[1] > pair.get("sincere", (0, 0, ()))[1]
                    for pair in pair_rows.values())
    print(f"paired_sarcastic_gt_sincere: returned_patterns={pattern_wins}/{len(pair_rows)} "
          f"flagged_subreads={flag_wins}/{len(pair_rows)}")
    higher = sum(pair["sincere"][2][0] > pair["sarcastic"][2][0] for pair in pair_rows.values())
    tied = sum(pair["sincere"][2][0] == pair["sarcastic"][2][0] for pair in pair_rows.values())
    print(f"sincere valence higher={higher} tied={tied} lower={len(pair_rows)-higher-tied}")
    assert len(interpreter_events) >= len(rows)
    print("Flags include clause and whole-message passes. The final score can discard a flagged pass.")
    print("Returned structural matches and internal penalty flags are separate signals.")
    print("These are synthetic diagnostics, not a sarcasm accuracy estimate or evidence that VADUGWI scores identify intent.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
