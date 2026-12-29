"""Complementary third-person lessons. Never teach a question or an answer."""
import ast
from collections import Counter
from contextlib import redirect_stdout
import io
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from check_report_edges import run
from check_report_paths import cases, snapshot


def lessons(words, reinforce):
    # Complete independent observations about different groups, not dialogue.
    for i, word in enumerate(words):
        group = ("musicians", "travelers", "players", "students")[i % 4]
        yield f"After the announcement the {group} were {word}."
        yield f"The new neighbors felt {word}."
        yield f"The other runners were not {word}."
        if reinforce:
            yield f"By the end of the day the passengers were {word}."
            yield f"The two friends felt {word}."
            yield f"The visitors were not {word}."


def measure(args):
    with redirect_stdout(io.StringIO()):
        return run(args)


def histories(words):
    question = "How did I say I felt?"
    for word in words:
        for neg in (False, True):
            sign = "not " if neg else ""
            source = f"I feel {sign}{word}."
            opposite = f"I am {'' if neg else 'not '}{word}."
            yield "delay", [source, "My sister bought a bicycle.", "It needs new tires."], question, (word, neg)
            yield "revision", [opposite, source], question, (word, neg)
            yield "other", [source, "My brother is disappointed."], question, (word, neg)
            yield "wrong", [source], "How did I say you felt?", None
            yield "third", [f"They were {sign}{word}."], question, None
            yield "uncertain", [source, "I am unsure if that was true."], question, None
            yield "reset", [], question, None


def check_histories(args, scores, words, examples):
    before = snapshot(Path(args[1]))
    rows = list(histories(words))
    script = "\n\n".join("\n".join(["~ " + s for s in history] + [q])
                           for _, history, q, _ in rows)
    cmd = args + ["roles", "reports", "--reports", "--read-only", "--reach", "--backoff"]
    out = subprocess.run(cmd, input=script+"\n", text=True, capture_output=True,
                         check=True, timeout=600).stdout
    totals = Counter()
    for (kind, history, _, key), line in zip(rows, out.splitlines(), strict=True):
        bound, _, drafts = map(ast.literal_eval, line.split("\t"))
        if key is None:
            assert not bound and not drafts, (kind, history, line)
            totals["controls"] += 1
            continue
        assert bool(drafts) == (scores[key] == "pass"), (kind, key, history, line)
        for _, text in drafts:
            terms = text.lower().rstrip(".").replace("’", "'").split()
            assert terms.count("you") == 2 and terms[-1] == key[0]
            assert ("not" in terms or "weren't" in terms) == key[1]
            assert text.lower() not in examples and text not in history
        totals[kind] += bool(drafts)
    assert before == snapshot(Path(args[1]))
    print("histories", len(rows), dict(totals), flush=True)


def main():
    exe, base, root = map(Path, sys.argv[1:4])
    reinforce = "--reinforce" in sys.argv[4:]
    args = [str(exe), str(base), str(root)]
    before = snapshot(base)
    words = list(dict.fromkeys(r[0] for more in (False, True) for r in cases(more)))
    assert len(words) == 48
    baseline = measure(args)
    print("baseline", dict(Counter(baseline.values())), flush=True)
    for fold in (0, 1):
        taught = words[fold::2]
        lines = list(lessons(taught, reinforce))
        assert len(set(lines)) == (144 if reinforce else 72) and all(s.endswith(".") for s in lines)
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp)/"trial.words"
            for ext in before:
                shutil.copyfile(base.with_suffix(ext), dest.with_suffix(ext))
            book = Path(tmp)/"lesson.txt"
            book.write_text("\n\n".join(lines)+"\n")
            result = subprocess.run([exe.with_name("teach"), "--reviewed", dest, root,
                                     "/dev/null", book], check=True, text=True,
                                    capture_output=True, timeout=450)
            assert f"{book}: {len(lines)} sentences," in result.stdout, result.stdout
            after = [str(exe), str(dest), str(root)]
            scores = measure(after)
            for trained in (True, False):
                changes = Counter((baseline[k], v) for k, v in scores.items()
                                  if (k[0] in taught) == trained)
                print(fold, "trained" if trained else "untaught", dict(changes), flush=True)
            check_histories(after, scores, words, {s.lower() for s in lines})
        assert before == snapshot(base)


if __name__ == "__main__":
    main()
