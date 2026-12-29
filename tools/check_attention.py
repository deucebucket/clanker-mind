"""Compare independent loopback processes across wake, dream and chat boundaries."""
from pathlib import Path
import shutil
import sys
import tempfile
import time

from check_reviews import exchange
from check_thoughts import launch, digest


def collect(url, until, rows):
    deadline = time.monotonic() + 3 * (until - max(rows, default=0)) + 15
    while time.monotonic() < deadline:
        sample = exchange(url, "/reflection")
        tick = sample["tick"]
        if tick and tick not in rows:
            assert tick > max(rows, default=0)
            rows[tick] = sample
        if tick >= until:
            return
        time.sleep(.17)
    raise AssertionError((until, list(rows)))


def comparable(rows):
    times = {r["at"]: t for t, r in rows.items()}
    normalized = {}
    for t, row in rows.items():
        item = {k: v for k, v in row.items() if k not in {"at", "age_ms"}}
        evidence = dict(item["evidence"])
        prior = evidence["prior_at"]
        if prior:
            evidence["prior_at"] = times[prior]
            assert times[prior] < t
        item["evidence"] = evidence
        normalized[t] = item
    return normalized


def run(source, folder, boundaries):
    path = folder/"mind.words"
    shutil.copyfile(source, path)
    before = digest(path)
    journal = Path(str(path)+".thoughts")
    state = Path(str(path)+".attention")
    rows = {}
    for stop in boundaries:
        journal.unlink(missing_ok=True)
        with launch(path) as url:
            fresh = path.with_suffix(".fresh")
            initial = digest(fresh)
            collect(url, stop, rows)
            assert digest(fresh) == initial
        assert state.stat().st_size <= 512
        if stop == 22:
            # Preserve a disposable sleeping worker separately for the chat test.
            nap = folder/"nap"
            nap.mkdir()
            (nap/path.name).hardlink_to(path)
            for sidecar in (state, fresh, Path(str(path)+".cursor")):
                shutil.copyfile(sidecar, nap/sidecar.name)
        print(stop, rows[max(rows)]["source"], flush=True)
        # Interrupted temporary files must never supersede a committed one.
        state.with_suffix(".attention.tmp").write_bytes(b"truncated")
    assert before == digest(path)
    assert any(r["phase"] == "dream" for r in rows.values())
    assert rows[max(rows)]["phase"] == "idle"
    return comparable(rows)


def interrupt(path):
    state = Path(str(path)+".attention")
    cursor = Path(str(path)+".cursor")
    fresh = path.with_suffix(".fresh")
    original = fresh.read_bytes()
    with launch(path) as url:
        resumed = {}
        collect(url, 23, resumed)
        assert resumed[23]["phase"] == "dream"
        assert state.exists()
        started = time.monotonic()
        exchange(url, "/hear", "trial\nI finished repairing my bicycle today.")
        print("dream interrupted in seconds", time.monotonic()-started, flush=True)
        assert not state.exists() and exchange(url, "/reflection")["tick"] == 0
    previous = int.from_bytes(cursor.read_bytes(), "little")
    for intervention in ("chat", "rollback", "corruption"):
        if intervention == "rollback":
            assert fresh.read_bytes() != original
            fresh.write_bytes(original)
        if intervention == "corruption":
            data = bytearray(state.read_bytes())
            data[-1] ^= 1
            state.write_bytes(data)
        rows = {}
        with launch(path) as url:
            collect(url, previous+1, rows)
        first = rows[min(rows)]
        assert first["tick"] > previous and first["source"] == "explore", first
        assert first["evidence"]["prior_at"] == 0
        previous = max(rows)
    print("chat, rollback and damage cleared attention while position advanced", flush=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        control = run(sys.argv[1], folder, [28])
        split = folder/"split"
        split.mkdir()
        actual = run(sys.argv[1], split, [4, 19, 22, 25, 28])
        assert len(control) == 28 and sum(r["phase"] == "dream" for r in control.values()) == 6
        assert actual == control, [t for t in sorted(actual.keys() | control.keys())
                                   if actual.get(t) != control.get(t)]
        print("matched", len(actual), "including", sum(r["phase"] == "dream"
              for r in actual.values()), "dreams", flush=True)
        interrupt(split/"nap"/"mind.words")
