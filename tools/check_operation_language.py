"""Test previously taught wording, withheld paraphrases and cross-context probes."""
from collections import Counter
from fractions import Fraction
from pathlib import Path
import tempfile

from check_learning import answer, server

# Input examples and independent oracle only. The running mind never sees
# the oracle, the paraphrases during training, or a list of English operations.
LESSONS = (
    ("What is the sum of {} and {}", "How much is {} plus {}", lambda a,b: a+b),
    ("What is the product of {} and {}", "What do you get by multiplying {} and {}", lambda a,b: a*b),
    ("Subtract {} from {}", "Take {} away from {}", lambda a,b: b-a),
    ("What is {} divided by {}", "Divide {} by {}", Fraction),
)


def run(folder):
    counts = Counter()
    with server(folder) as ask:
        for lesson, _, operation in LESSONS:
            prompt = lesson.format(12, 3)
            result = operation(12, 3)
            reply = ask("teacher", f"{prompt} = {result}")
            if answer(reply) == str(result):
                counts["learned"] += 1
            else:
                counts["unsupported"] += 1
    with server(folder) as ask:
        for lesson, paraphrase, operation in LESSONS:
            for i in range(1, 33):
                a, b = 101+i*3, i
                if i % 2 == 0:
                    a,b = b,a
                for kind, form in [("same",lesson), ("unseen",paraphrase)]:
                    result = ask("learner", form.format(a,b)+"?")
                    text = answer(result)
                    if result["reply"]["calculation"] is None and text:
                        counts[kind, "fallback"] += 1
                    state = "silent" if text is None else "correct" if text == str(operation(a,b)) else "wrong"
                    counts[kind, state] += 1
                distractors = [
                    f"Do you remember page {a} and chapter {b}?",
                    f"Is that {a} meters or {b} seconds?",
                    f"My appointment is on {a} May at {b}.",
                    f"There are {a} bikes and {b} trains.",
                    f"How many days are between versions {a} and {b}?",
                    f"{lesson.format(a,b)}? What does it mean?",
                ]
                for s in distractors:
                    control = ask("learner",s)
                    if answer(control) is not None:
                        counts["control_reply"] += 1
                        counts["control_calc"] += control["reply"]["calculation"] is not None
                    counts["controls"] += 1
    print(dict(counts), flush=True)
    assert counts["learned"] == 4 and counts["same","correct"] == 128
    assert counts["control_calc"] == 0
    assert counts["controls"] == 768


if __name__=="__main__":
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(tmp))
