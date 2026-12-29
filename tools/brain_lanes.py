#!/usr/bin/env python3
"""Measure independent clanker-mind processes against one frozen weights file.

The report contains timings, counts, hashes and failure classes only. Each lane
gets a private copy of the single input .words file and private writable state.
"""
from __future__ import annotations

import argparse
import concurrent.futures
import hashlib
import json
import random
import shutil
import re
import subprocess
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PROGRAM = ROOT / "target/release/clanker-mind"
ENGINE = ROOT / "clanker"
REQUEST_TIMEOUT = 30.0
START_TIMEOUT = 60.0


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


HTTP = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect)


def synthetic_sequence(turns: int) -> list[str]:
    """Same private, generated remarks for every lane; no source text involved."""
    rng = random.Random(0x5E_2026)
    syllables = ("brel", "nuv", "kesh", "dori", "vask", "luma", "tovin", "zhek")
    seq = []
    for _ in range(turns):
        words = [rng.choice(syllables) + str(rng.randrange(97)) for _ in range(5)]
        seq.append("Private synthetic sequence " + " ".join(words) + ".")
    return seq


def rss_kib(pid: int) -> int | None:
    try:
        for line in (Path("/proc") / str(pid) / "status").read_text().splitlines():
            # VmHWM is the kernel-maintained resident high-water mark.
            if line.startswith("VmHWM:"):
                return int(line.split()[1])
    except (OSError, ValueError):
        pass
    return None


def request(port: int, path: str, body: bytes | None = None) -> bytes:
    headers = {"X-Clanker": "1", "X-Clanker-Key": "0123456789abcdef"}
    req = urllib.request.Request(f"http://127.0.0.1:{port}{path}", data=body, headers=headers)
    with HTTP.open(req, timeout=REQUEST_TIMEOUT) as response:
        return response.read()


def wait_ready(proc: subprocess.Popen, log_path: Path) -> tuple[int, float]:
    start = time.perf_counter()
    deadline = start + START_TIMEOUT
    last_error: Exception | None = None
    while time.perf_counter() < deadline:
        if proc.poll() is not None:
            raise RuntimeError("server_exit")
        try:
            banner = re.search(r"^http://127\.0\.0\.1:(\d+)/$", log_path.read_text(errors="replace"), re.M)
            if banner:
                port = int(banner[1])
                request(port, "/state")
                return port, time.perf_counter() - start
        except (OSError, urllib.error.URLError) as exc:
            last_error = exc
        time.sleep(0.1)
    raise TimeoutError("startup_timeout") from last_error


def digest(path: Path) -> bytes:
    h = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            h.update(chunk)
    return h.digest()


def lane(index: int, frozen: Path, sequence: list[str]) -> dict:
    """One child. All textual output and response content are discarded."""
    with tempfile.TemporaryDirectory(prefix=f"brain-lane-{index}-") as raw:
        folder = Path(raw)
        weights = folder / "mind.words"
        shutil.copyfile(frozen, weights)
        source_digest = digest(frozen)
        input_digest = digest(weights)
        if input_digest != source_digest:
            raise RuntimeError("copy_mismatch")
        command = [str(PROGRAM), str(weights), "--repo", str(ENGINE), "--port", "0"]
        log_path = folder / "server-output"
        started = time.perf_counter()
        with log_path.open("wb") as log:
            proc = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=log,
                                    stderr=subprocess.STDOUT, close_fds=True)
            try:
                port, startup = wait_ready(proc, log_path)
                startup_rss = rss_kib(proc.pid)
                latencies = []
                hashes = []
                for remark in sequence:
                    payload = f"brain-lane\n{remark}".encode()
                    before = time.perf_counter()
                    response = request(port, "/hear", payload)
                    latencies.append(time.perf_counter() - before)
                    # Keep only stable reply content. Per-process counters and timings vary.
                    decoded = json.loads(response)
                    stable = decoded["reply"]
                    hashes.append(hashlib.sha256(json.dumps(stable, sort_keys=True,
                                                            separators=(",", ":")).encode()).hexdigest())
                after_digest = digest(frozen)
                output_files = sorted(p.name for p in folder.iterdir())
                return {"lane": index, "port": port, "startup_s": startup,
                        "elapsed_s": time.perf_counter() - started,
                        "rss_start_peak_kib": startup_rss, "rss_peak_kib": rss_kib(proc.pid),
                        "hear_count": len(latencies), "hear_mean_s": sum(latencies) / max(1, len(latencies)),
                        "hear_max_s": max(latencies, default=0.0), "replies": hashes,
                        "source_unchanged": source_digest == after_digest,
                        "private_weights": not weights.samefile(frozen),
                        "files": output_files, "failure": None}
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    try:
                        proc.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        proc.kill()
                        proc.wait(timeout=5)


def run(weights: Path, lanes: int, turns: int, jobs: int) -> dict:
    total_started = time.perf_counter()
    weights = weights.resolve(strict=True)
    if weights.suffix != ".words" or not weights.is_file():
        raise ValueError("weights_must_be_words_file")
    if not PROGRAM.is_file() or not ENGINE.is_dir():
        raise FileNotFoundError("release_binary_or_engine_missing")
    if min(turns, lanes, jobs) < 1:
        raise ValueError("positive_counts_required")
    frozen_digest = digest(weights).hex()
    sequence = synthetic_sequence(turns)
    results: list[dict] = []
    # The bounded executor lets lanes queue without multiplying simultaneous load.
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        futures = {pool.submit(lane, i, weights, sequence): i for i in range(lanes)}
        for future in concurrent.futures.as_completed(futures):
            i = futures[future]
            try:
                results.append(future.result())
            except Exception as exc:
                kind = type(exc).__name__
                if isinstance(exc, RuntimeError) and str(exc) in {"server_exit", "copy_mismatch"}:
                    kind = str(exc)
                results.append({"lane": i, "failure": kind})
    results.sort(key=lambda x: x["lane"])
    ports = [r["port"] for r in results if "port" in r]
    reply_sets = [r.get("replies") for r in results if r.get("failure") is None]
    deterministic = len(reply_sets) == lanes and all(x == reply_sets[0] for x in reply_sets[1:])
    unchanged = digest(weights).hex() == frozen_digest
    return {"weights_sha256": frozen_digest, "lanes": lanes, "turns": turns, "jobs": jobs,
            "wall_s": time.perf_counter() - total_started,
            "unique_ports": len(ports) == len(set(ports)), "deterministic": deterministic,
            "isolation": unchanged and len(ports) == lanes and all(r.get("source_unchanged") and r.get("private_weights") for r in results if "port" in r),
            "failures": sum(r.get("failure") is not None for r in results), "results": results}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--weights", required=True, type=Path, help="one frozen .words file")
    parser.add_argument("--lanes", type=int, default=4)
    parser.add_argument("--turns", type=int, default=10)
    parser.add_argument("--jobs", type=int, choices=(1, 2), default=2, help="maximum simultaneous test system processes")
    args = parser.parse_args()
    if min(args.lanes, args.turns, args.jobs) < 1:
        parser.error("lanes, turns and jobs must be positive")
    report = run(args.weights, args.lanes, args.turns, args.jobs)
    print(json.dumps(report, sort_keys=True, separators=(",", ":")))
    # The kernel may legitimately reuse a port after an earlier lane has exited.
    return int(report["failures"] != 0 or not report["isolation"] or not report["deterministic"])


if __name__ == "__main__":
    raise SystemExit(main())
