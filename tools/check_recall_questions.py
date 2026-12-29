"""Inspect clarification candidates, without speaking or training on them."""
import ast
from collections import Counter
from pathlib import Path
import subprocess
import sys

from check_report_paths import snapshot


def requests():
    for verb in ("say", "report", "mention", "tell you"):
        for clause in ("I felt", "I feel", "I was feeling", "I am feeling"):
            for frame in ("How did I {} {}?", "How did I {} that {}?", "What did I {} about how {}?"):
                yield frame.format(verb, clause)


def main():
    before = snapshot(Path(sys.argv[2]))
    probes = list(requests())
    cases = [(q, h, known, True) for q in probes for h, known in (
        ("", 0), ("I felt sad.", 1), ("She felt sad.", 0),
        ("I felt sad. I take that back.", 0))]
    for q in probes:
        for unrelated in (q.replace("did I", "did she"), q.replace(" I f", " she f")
                          .replace(" I was", " she was").replace(" I am", " she is"),
                          q[:-1] + ".", "Why " + q.lower()):
            cases.append((unrelated, "", 0, False))
    script = "\n\n".join(("~ " + h + "\n" if h else "") + q for q, h, _, _ in cases)
    cmd = sys.argv[1:4] + ["roles", "reports", "--prefer-reports", "--read-only", "--inspect-gaps"]
    result = subprocess.run(cmd, input=script + "\n", text=True, capture_output=True,
                            timeout=900, check=True)
    paths = {}
    for (q, h, expected, eligible), line in zip(cases, result.stdout.splitlines(), strict=True):
        known, local, coherent = map(ast.literal_eval, line.split("\t"))
        assert known == expected, (q, h, known)
        if known or not eligible:
            assert not local and not coherent, (q, h)
            continue
        assert paths.setdefault(q, (local, coherent)) == (local, coherent)
        for _, text in local + coherent:
            assert text.endswith("?") and text.lower() != q.lower()
    assert snapshot(Path(sys.argv[2])) == before and len(paths) == 48
    print(len(cases), "cases", len(paths), "distinct eligible questions")
    for i in (0, 1):
        tops = Counter(pair[i][0][1] if pair[i] else None for pair in paths.values())
        print(("local", "coherent")[i], tops)
        for past in (False, True):
            shortlist = Counter()
            for q, pair in paths.items():
                if (" felt?" in q or " was feeling?" in q) != past:
                    continue
                shortlist[next((text for _, text in pair[i]
                                if compatible(text, past)), None)] += 1
            print("past" if past else "present", shortlist)


def compatible(text, past):
    # A necessary surface check for a direct question about the feeling.
    # Do not turn a question about cause into a request for the state itself.
    tokens = text.lower().rstrip("?").split()
    verbs = (("did", "feel"), ("were", "feeling")) if past else (
        ("do", "feel"), ("are", "feeling"))
    return (tokens[:1] == ["how"] and "you" in tokens
            and any(aux in tokens and verb in tokens
                    and tokens.index(aux) < tokens.index("you") < tokens.index(verb)
                    for aux, verb in verbs))


if __name__ == "__main__":
    main()
