"""Replay complete exchanges with unconstrained replies, including the lead-in."""
import ast
from collections import Counter
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from check_report_school import lessons, snapshot, cases


def probes():
    for i, word in enumerate(("happy", "glad", "joyful", "excited", "calm", "grateful",
                              "hopeful", "angry", "nervous", "sad", "anxious", "relieved",
                              "afraid", "confident", "shocked", "lonely")):
        for negative in (False, True):
            sign = "not " if negative else ""
            opening = ("We just got home from the garage.", "I got the results of my exam.",
                       "The neighbors invited me over.", "My sister called this morning.")[i%4]
            report = f"I feel {sign}{word}."
            question = ("How did I say I felt?", "How did I tell you that I was feeling?")[i%2]
            yield (word, negative), [opening, report, "My friend is excited.", question]


def talk(args, histories, mode):
    script = "\n\n".join("\n".join(history) for _, history in histories)+"\n"
    proc = subprocess.run(args+["roles", "reports", "--reports"]+mode, input=script,
                          text=True, capture_output=True, check=True, timeout=1000)
    rows = [tuple(map(ast.literal_eval, line.split("\t"))) for line in proc.stdout.splitlines()]
    assert len(rows) == len(histories)*4
    return [rows[i:i+4] for i in range(0, len(rows), 4)]


def trial(args, examples, prefer):
    unchanged = snapshot(Path(args[1]))
    histories = list(probes())
    evidence = talk(args, histories, ["--read-only", "--reach", "--backoff"])
    ordinary = talk(args, histories, [])
    competing = talk(args, histories, ["--prefer-reports" if prefer else "--compete-reports"])
    counts = Counter()
    winners = Counter()
    for (key, history), audit, base, changed in zip(histories, evidence, ordinary, competing, strict=True):
        assert base[:3] == changed[:3]
        assert all(not row[2] for row in audit[:3])
        bound, _, paths = audit[-1]
        checked = {s for _, s in paths}
        report, said, pool = changed[-1]
        if bound:
            assert report == (*key, 2), (key, report)
        if not checked:
            assert changed == base
        assert checked.issubset(pool)
        assert checked.isdisjoint(examples)
        assert not any(text in history for text in checked)
        if prefer and checked:
            assert said in checked
            terms = said.lower().replace("’", "'").rstrip(".").split()
            assert terms[-1] == key[0] and terms.count("you") == 2
            assert ("not" in terms or "weren't" in terms) == key[1]
            assert not set(terms) & {"i", "she", "they", "would", "very", "so"}
        winners[said] += 1
        counts.update(bound=bound, available=int(bool(checked)), baseline=int(base[-1][1] in checked),
                      won=int(said in checked), changed=int(said != base[-1][1]),
                      copied=int(said in examples or said in history),
                      denied_wins=int(key[1] and said in checked))
        print(key, [r[1] for r in changed], "before", base[-1][1])
    assert unchanged == snapshot(Path(args[1]))
    print("dialogues", len(histories), dict(counts), "distinct", len(winners), flush=True)


if __name__ == "__main__":
    exe, base, root = map(Path, sys.argv[1:4])
    before = snapshot(base)
    words = list(dict.fromkeys(r[0] for more in (False, True) for r in cases(more)))
    lines = list(lessons(words, True))
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp)/"trained.words"
        for ext in before:
            shutil.copyfile(base.with_suffix(ext), copy.with_suffix(ext))
        book = Path(tmp)/"observations.txt"
        book.write_text("\n\n".join(lines)+"\n")
        result = subprocess.run([exe.with_name("teach"), "--reviewed", copy, root,
                                 "/dev/null", book], check=True, text=True,
                                capture_output=True, timeout=450)
        assert f"{book}: {len(lines)} sentences," in result.stdout
        trial([str(exe), str(copy), str(root)], set(lines), "--prefer-reports" in sys.argv[4:])
    assert before == snapshot(base)
