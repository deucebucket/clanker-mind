"""Check boundaries, sentence ownership and consequences in frozen conversations."""
import ast
from pathlib import Path
import subprocess
import sys
from check_scope_bridge import snapshot


def cases():
    for intro in ("Hi", "Hey", "Hello", "Hiya"):
        for separator in (", ", ",", " ", " — ", "! ", ". ", "? "):
            for question in ("how are you?", "how's it going?", "how are you feeling?",
                             "how do you feel?", "how’s it going?"):
                same = separator[0] not in ".!?"
                yield intro + separator + question, ["Start", "Introduction" if same else "Start"], [2, 1, 0]
    for word in ("fine", "good", "happy", "tired", "sad"):
        for start in ("I'm ", "I am ", "I’m ", ""):
            report = start + word
            for extra in ("and I feel safe", "also I slept", "plus I have help"):
                yield report + ", " + extra + ".", ["Start", "Addition"], [0, 0, 2]
            for join in ("but", "yet", "however"):
                yield report + ", " + join + " you missed my question.", ["Start", "Contrast", "Contrast"], [0, 0, 2]
            for alt in ("or nervous?", "or just sleepy?", "or tired today?"):
                yield report + ", " + alt, ["Start", "Alternative"], [0, 0, 0]
                yield report + ", worried, " + alt, ["Start", "List", "Alternative"], [0, 0, 0]
                yield report + ". Worried, " + alt, ["Start", "Start", "Alternative"], [0, 0, 2]
            for opener in ("Well", "Honestly", "Actually"):
                yield opener + ", " + report + ".", ["Start", "Introduction"], [0, 0, 2]
            for aside in ("I think", "I guess", "actually"):
                yield report + ", " + aside + ", and resting.", ["Start", "Aside", "Addition"], [0, 0, 2]
                yield report + ", " + aside + ", or worried?", ["Start", "Aside", "Alternative"], [0, 0, 0]
            for prefix in ("If it helps", "Unless it rains", "My friend said"):
                yield prefix + ", " + report + ".", ["Start", "Continuation"], [0, 0, 0]
    for n in ("1,250", "7,100,090", "42.56", "3,219.02"):
        for subject in ("Rows", "Visitors", "Entries", "Birds"):
            yield f"{subject} total {n}, and counting.", ["Start", "Addition"], [0, 0, 0]


def run(binary, bank, engine):
    rows = list(cases())
    assert len(rows) == len(set(t for t, *_ in rows)) == 696
    before = snapshot(Path(bank))
    batch = ''.join("user\tHello.\nmind\tHow are you?\nuser\t" + t + "\n\n" for t, *_ in rows)
    result = subprocess.run([binary, bank, engine, "roles", "act-probe", "--read-only", "--links"],
                            input=batch, capture_output=True, text=True, check=True, timeout=240)
    assert before == snapshot(Path(bank))
    lines = iter(result.stdout.splitlines())
    for text, expected, answer in rows:
        next(lines)
        next(lines)
        spans, sources, _ = map(ast.literal_eval, next(lines).split("\t"))
        assert [s[-1] for s in spans] == expected, (text, spans)
        assert sources == answer, (text, sources, spans)
        pos = sentence = 0
        raw = text.encode()
        for a, b, role, group, link in spans:
            sentence += link == "Start"
            assert group == sentence and pos <= a < b <= len(raw)
            assert not any(c.isalnum() for c in raw[pos:a].decode())
            assert raw[a:b].decode().strip() and role
            pos = b
        assert not any(c.isalnum() for c in raw[pos:].decode())
    assert next(lines, None) is None
    print(len(rows), "boundary and binding cases passed")


if __name__ == "__main__":
    run(*sys.argv[1:])
