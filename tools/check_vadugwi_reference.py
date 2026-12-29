"""Check the reader examples printed in docs/vadugwi.md against the submodule."""
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "clanker"))
from engine.pendulum import compute_vadug


def main():
    guide = (ROOT / "docs/vadugwi.md").read_text(encoding="utf-8")
    table = guide.split("## 14. Check the numbers\n", 1)[1].split("\n\n")[1]
    rows = table.splitlines()[2:]
    if len(rows) != 14:
        raise SystemExit(f"Expected 14 reference readings, found {len(rows)}")
    failures = []
    for row in rows:
        text, side, numbers = (s.strip() for s in row.strip("|").split("|"))
        if side not in {"speaker", "listener"}:
            raise ValueError(side)
        reading, _ = compute_vadug(text, perspective=side)
        actual = [getattr(reading, axis) for axis in "vadugwi"]
        if actual != list(map(int, numbers.split())):
            failures.append(f"{side} {text!r} expected {numbers}, got {actual}")
    if failures:
        raise SystemExit("\n".join(failures))
    print(f"All {len(rows)} documented readings match.")


if __name__ == "__main__":
    main()
