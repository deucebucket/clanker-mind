"""Equal-dose isolated training. No dialogue, answers, or test wording in lessons."""
from collections import Counter
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from check_affect_frames import suite, snapshot


def lessons(taught, varied):
    for word in taught:
        yield f"After the announcement the passengers felt {word}."
        yield f"The returning musicians {'were' if varied else 'felt'} {word}."
        yield f"By the end of practice the players {'seemed very' if varied else 'felt'} {word}."


def test_rows():
    yield from dict.fromkeys(suite())
    for name in ("Jules", "Nora", "Harold", "Jane"):
        for word in ("tall", "wooden", "married", "round", "yellow", "expensive",
                     "open", "heavy", "blue", "square", "alive", "available"):
            yield "nonemotion", f"{name} is {word}.", ""
        for thing in ("Metal", "Wood", "Water", "Traffic", "Music", "Rain"):
            yield "ambiguous_subject", f"{thing} is calm near {name}.", ""
            yield "ambiguous_subject", f"{thing} is calm.", ""


def main():
    exe, base, repo = map(Path, sys.argv[1:])
    rows = list(dict.fromkeys(test_rows()))
    prompt = "\n".join(t for _, t, _ in rows) + "\n"
    def read(dest):
        before = snapshot(dest)
        out = subprocess.run([exe, dest, repo, "roles", "affect-frames", "--read-only"],
                             input=prompt, text=True, capture_output=True, check=True, timeout=180)
        actual = out.stdout.splitlines()
        assert len(actual) == len(rows) and snapshot(dest) == before
        return actual
    original = snapshot(base)
    prior = read(base)
    for kind in ("nonemotion", "ambiguous_subject"):
        hits = [text for (k, text, _), result in zip(rows, prior, strict=True) if k == kind and result]
        print(kind, len(hits), "/", sum(k == kind for k, _, _ in rows), hits[:5])
    words = ["afraid", "pleased", "elated", "optimistic", "furious"]
    for fold in (0, 1):
        taught = words[fold::2]
        for varied in (False, True):
            with tempfile.TemporaryDirectory() as folder:
                dest = Path(folder) / "copy.words"
                for ext in original:
                    shutil.copyfile(base.with_suffix(ext), dest.with_suffix(ext))
                lesson = Path(folder) / "book.txt"
                lines = list(lessons(taught, varied))
                assert all(line.endswith(".") and line.lower() not in prompt.lower() for line in lines)
                lesson.write_text("\n\n".join(lines) + "\n")
                log = subprocess.run([exe.with_name("teach"), "--reviewed", dest, repo,
                                      "/dev/null", lesson], text=True, capture_output=True,
                                     timeout=450, check=True)
                assert f"{lesson}: {len(lines)} sentences," in log.stdout, log.stdout
                after = read(dest)
                changes = Counter()
                for (_, text, expected), old, new in zip(rows, prior, after, strict=True):
                    if old == new:
                        continue
                    assert not old and new == expected and new.split()[3] in taught, (text, old, new)
                    changes[new.split()[3]] += 1
                print(fold, "varied" if varied else "same", dict(changes), flush=True)
                assert snapshot(base) == original


if __name__ == "__main__":
    main()
