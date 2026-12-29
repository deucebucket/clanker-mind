"""Check full off-line training against clean controls without live files."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT/"target/release/examples"


def run(command, path, *args):
    return subprocess.run([EXAMPLES/command, "--reviewed", path, ROOT/"clanker", *args],
                          capture_output=True, text=True, check=True).stdout


def main():
    with TemporaryDirectory() as folder:
        work = Path(folder)
        talks = work/"train.txt"
        book = work/"book.txt"
        tutor = work/"lessons.txt"
        baseline = work/"base.words"
        mixed = work/"mixed.words"
        groups = [f"Do you remember the garden {i}?\nYes!\nThe fountain was here.\nIt was blue."
                  for i in range(20)]
        groups += [f"Are these {'bright '*n}flowers your favorites?\nI like the blue ones."
                   for n in (5,10,15,30,50,70,90,120)]
        lesson = "What color was the fountain?\n* It was blue.\n- It was red."
        for name in ("teach","tutor","trial"):
            out = subprocess.run([EXAMPLES/name, baseline, ROOT/"clanker", talks], capture_output=True,text=True)
            assert out.returncode != 0 and "--reviewed" in out.stderr and not baseline.exists()
        for flag in ("--talk","--book"):
            out = subprocess.run([EXAMPLES.parent/"clanker-mind",baseline,flag,talks],capture_output=True,text=True,timeout=5)
            assert out.returncode != 0 and "--reviewed" in out.stderr and not baseline.exists()
        for path in (baseline, mixed):
            data = []
            for group in groups:
                data.append(group)
                if path == mixed:
                    data.extend(["Where am I?\nI live in the.\nI do too!",
                                 "Should we go now?\nI want to…", "A lone turn.",
                                 "I have been thinking\nWhat time is it?"])
            talks.write_text(("\r\n \t\r\n" if path==mixed else "\n\n").join(data))
            book.write_text("The blue flowers grew by a fountain.\n\n"+
                            ("The impossible sentinel was wandering through the" if path==mixed else ""))
            output = run("teach", path, talks, book)
            assert "96 turns," in output and "1 sentences" in output, output
            tutor.write_text(lesson + ("\n\nWhat color was the fountain?\n* It was\n- It was blue."
                                        if path==mixed else ""))
            assert "1 of 1 lessons taught" in run("tutor", path, tutor, "2")
        for ext in (".words",".fresh",".mind"):
            a,b = baseline.with_suffix(ext),mixed.with_suffix(ext)
            assert a.exists() and a.read_bytes() == b.read_bytes(), ext
        print("PASS identical words, fresh and mind files after 28 complete groups, 112 malformed groups, a clipped book tail and a clipped lesson")


if __name__ == "__main__":
    main()
