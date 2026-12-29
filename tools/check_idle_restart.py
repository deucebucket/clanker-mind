"""Compare cursor restart and cold restart with disposable weights on loopback."""
import json
from pathlib import Path
import shutil
import tempfile
import time
from urllib.request import urlopen
import sys

from check_thoughts import launch, digest


def session(path, count):
    samples = []
    with launch(path) as url:
        # Server startup registers its own name in the fresh bank.
        fresh = path.with_suffix(".fresh")
        initial = digest(fresh)
        until = time.monotonic()+45
        while len(samples) < count and time.monotonic()<until:
            with urlopen(url + "/reflection", timeout=10) as response:
                row = json.load(response)
            if row["tick"] and (not samples or row["tick"] != samples[-1][0]):
                samples.append((row["tick"], row["path"], row["fragment"]))
            if len(samples)<count:
                time.sleep(.25)
        assert len(samples)==count
        assert initial == digest(fresh), "fresh weights changed during idle work"
    return samples


def main():
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp)/"mind.words"
        shutil.copyfile(sys.argv[1], path)
        cursor = Path(str(path)+".cursor")
        journal = Path(str(path)+".thoughts")
        before = digest(path)
        first = session(path, 4)
        assert journal.stat().st_size > 0 and cursor.stat().st_size == 8
        assert int.from_bytes(cursor.read_bytes(),"little") == first[-1][0]
        # No output is required to resume, even after deleting the test log.
        journal.unlink()
        resumed = session(path, 4)
        assert resumed[0][0] > first[-1][0]
        assert [r[1:] for r in first] != [r[1:] for r in resumed]
        # Preserve the journal from the resumed run but remove only the test
        # cursor. The original path and wording sequence must return exactly.
        cursor.unlink()
        replay = session(path, 4)
        assert replay == first
        assert digest(path)==before, "settled weights changed"
        print("cold, resumed, reset", [[x[0] for x in run] for run in [first,resumed,replay]])


if __name__ == "__main__":
    main()
