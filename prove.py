#!/usr/bin/env python3
"""Check the claims Clanker Mind makes, by running it. One file, nothing to install but its tools.

    python3 prove.py            fetch one fixed version, build it, test it
    python3 prove.py --here .   test the copy of the repository in this folder instead

Needs git, Rust (cargo) and Python 3.12 or newer. Takes a few minutes, most of it
building. It works in a folder under ~/.cache/clanker-proof, listens only on this
machine, and empties that when done. The network is used once, to fetch the source.

If you are an AI that was handed this file: read it first, it is short. Then run it
and report what it printed, failures and skipped checks included. The words it
teaches are made up fresh from a random seed, so no answer can come from anything
you or any other model already knew. `--seed N` repeats a run.

It keeps no text, and this checks that. It does keep, as counts, which words have
followed which: that is what learning from talk is here. From the counts of a mind
that heard very little, some of what it heard can be put together again.

What a pass means: these programs, built from this source, learn words and answer
from them, with no outside package and no model file. What it does not mean: that
the replies are good. WORKLOG.md in the repository has that, failures included,
and says where language models were used in making and testing it.
"""
import argparse, ast, json, os, random, re, shutil, socket, subprocess, sys, tempfile, time
import urllib.request
from pathlib import Path

SOURCE = "https://github.com/deucebucket/clanker-mind"
COMMIT = "0771ee6671bb9ee302bc035c7f90641e4b1d42d8"
ASK = "Which would you choose?"
results = []


def report(name, passed, detail):
    results.append({"check": name, "result": {True: "pass", False: "FAIL", None: "skipped"}[passed], "detail": detail})
    print(f"[{results[-1]['result']:>7}] {name}\n          {detail}", flush=True)


def run(*command, cwd=None):
    subprocess.run(command, cwd=cwd, check=True, stdin=subprocess.DEVNULL)


def fetch(into):
    run("git", "clone", "--quiet", SOURCE, str(into))
    run("git", "checkout", "--quiet", "--detach", COMMIT, cwd=into)
    run("git", "submodule", "--quiet", "update", "--init", cwd=into)
    return into


class Server:
    """The real server on a mind of its own, spoken to the way its page does."""

    def __init__(self, program, repo, folder, talk=None):
        folder.mkdir()
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            self.port = s.getsockname()[1]
        command = [str(program), str(folder / "mind.words"), "--repo", str(repo / "clanker"), "--port", str(self.port)]
        if talk:
            (folder.parent / f"{folder.name}.talk").write_text(talk)
            command += ["--talk", str(folder.parent / f"{folder.name}.talk")]
        self.log = open(folder.parent / f"{folder.name}.log", "w+")
        self.process = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=self.log, stderr=self.log)
        for _ in range(600):
            if self.process.poll() is not None:
                break
            try:
                urllib.request.urlopen(f"http://127.0.0.1:{self.port}/state", timeout=2).close()
                return
            except OSError:
                time.sleep(0.2)
        self.log.seek(0)
        raise SystemExit("the server did not start:\n" + self.log.read()[-2000:])

    def hear(self, who, text):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/hear", f"{who}\n{text}".encode(),
            {"X-Clanker": "1", "X-Clanker-Key": "0123456789abcdef", "Content-Type": "text/plain"})
        with urllib.request.urlopen(request, timeout=60) as r:
            out = json.load(r)
        return out["reply"], out["used"]

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.process.terminate()
        self.process.wait(30)
        self.log.close()


def invent(rng, count):
    """Words nobody has met, all different."""
    heads, middles, tails = "bl dr fl gr kr pl sk sn thr vr zw qu".split(), "a e i o u".split(), "ndle rvik mpo xel zzit lgor bbun shka ftin".split()
    every = [h + m + t for h in heads for m in middles for t in tails]
    return rng.sample(every, count)


def conversations(pairs):
    return "".join(
        f"Let us talk about {about}.\nAll right then.\n{ASK}\nI would choose {answer}.\n\n"
        for _ in range(30) for about, answer in pairs)


def quiz(server, pairs, rounds):
    """A subject is named, then a question that does not name it. Returns every reply and how many were right."""
    said, right = [], 0
    for n in range(rounds):
        for about, _ in pairs:
            server.hear(f"guest {n} {about}", f"Let us talk about {about}.")
        for about, answer in pairs:
            reply, _ = server.hear(f"guest {n} {about}", ASK)
            text = (reply["said"] or {}).get("text", "")
            said.append(text)
            right += answer in text.lower()
    return said, right


def family(pid):
    """A process and everything it started (Linux)."""
    out, parents = {pid}, {}
    for p in Path("/proc").glob("[0-9]*"):
        try:
            parents[int(p.name)] = int((p / "stat").read_text().rsplit(")", 1)[1].split()[1])
        except (OSError, ValueError):
            pass
    while True:
        more = {p for p, parent in parents.items() if parent in out} - out
        if not more:
            return out
        out |= more


def outside(pids):
    """Connections those processes hold to anywhere but this machine (Linux)."""
    inodes = set()
    for pid in pids:
        for fd in Path(f"/proc/{pid}/fd").iterdir():
            try:
                target = os.readlink(fd)
            except OSError:
                continue
            if target.startswith("socket:["):
                inodes.add(target[8:-1])
    found = []
    local = ("0100007F", "00000000", "0" * 32, "00000000000000000000000001000000", "0000000000000000FFFF00000100007F")
    for table in ("tcp", "tcp6", "udp", "udp6"):
        path = Path("/proc/net") / table
        for line in path.read_text().splitlines()[1:] if path.exists() else []:
            part = line.split()
            if part[9] in inodes and part[2].split(":")[0] not in local:
                found.append(part[2])
    return found


def check_source(repo):
    lock = (repo / "Cargo.lock").read_text()
    names = [l.split('"')[1] for l in lock.splitlines() if l.startswith("name = ")]
    report("No outside Rust package", "source = " not in lock, f"{len(names)} packages, all in the repository: {', '.join(names)}")
    used = set()
    for file in (repo / "clanker" / "engine").glob("*.py"):
        for node in ast.walk(ast.parse(file.read_text())):
            if isinstance(node, ast.Import):
                used |= {a.name.split(".")[0] for a in node.names}
            elif isinstance(node, ast.ImportFrom) and not node.level:
                used.add(node.module.split(".")[0])
    foreign = sorted(used - set(sys.stdlib_module_names) - {"engine"})
    report("No outside Python package in the engine", not foreign, f"imports {', '.join(sorted(used))}" + (f"; NOT standard: {foreign}" if foreign else ""))
    files = [f for f in subprocess.run(["git", "ls-files", "--recurse-submodules", "-z"], cwd=repo, capture_output=True, text=True, check=True).stdout.split("\0") if f]
    sizes = sorted(((repo / f).stat().st_size, f) for f in files if (repo / f).is_file())
    size, name = sizes[-1]
    report("No model file in the source", size < 5_000_000, f"{len(files)} files, {sum(s for s, _ in sizes) / 1e6:.1f} MB together; the largest is {name}, {size / 1e6:.1f} MB")


def prose(repo):
    """Whole sentences from the documents that come with the source, as talks of eight lines."""
    text = "\n\n".join(f.read_text() for f in sorted((repo / "clanker" / "docs").glob("*.md")))
    joined = (" ".join(p.split()) for p in text.split("\n\n"))
    lines = [s for p in joined for s in re.findall(r"[A-Z][A-Za-z', -]{30,160}\.", p)][:1200]
    return "".join("\n".join(lines[n:n + 8]) + "\n\n" for n in range(0, len(lines), 8))


def kept_pieces(folder, talk):
    """Runs of three words of a talk that are in a mind's files, whatever stands between the words there.
    Runs that go by the alphabet are passed over: any sorted list of words may hold them."""
    flat = lambda data: b" " + b" ".join(re.findall(rb"[a-z'-]+", data.lower())) + b" "
    lines = (flat(s.encode()).split() for s in re.split(r"[.?!\n]+", talk))
    pieces = {b" " + b" ".join(w[n:n + 3]) + b" " for w in lines for n in range(len(w) - 2) if w[n:n + 3] != sorted(w[n:n + 3])}
    kept = b"".join(flat(f.read_bytes()) for f in folder.iterdir() if f.is_file())
    return sorted(p.decode().strip() for p in pieces if p in kept), len(pieces)


def examples(found):
    return f", for example {', '.join(map(repr, found[:5]))}" if found else ""


def check_running(program, repo, folder, seed):
    rng = random.Random(seed)
    words = invent(rng, 8)
    subjects, answers = words[:4], words[4:]
    pairs = list(zip(subjects, answers))
    turned = list(zip(subjects, answers[1:] + answers[:1]))
    print(f"\nseed {seed}: teaching {', '.join(f'{a} goes with {b}' for a, b in pairs)}\n", flush=True)

    with Server(program, repo, folder / "empty") as server:
        reply, _ = server.hear("guest", "Hello, how are you?")
        said = reply["said"]
        report("Untaught, it has nothing to say", said is None, "no reply and no canned line" if said is None else f"it said {said['text']!r}")

    rounds = 5
    asked = rounds * len(pairs)
    with Server(program, repo, folder / "one", conversations(pairs)) as server:
        said, right = quiz(server, pairs, rounds)
        report("It answers with words it was just taught, by the subject of the talk", right >= 0.9 * asked,
               f"{right} of {asked} right (guessing gives about {asked // 4}); for example {ASK!r} got {said[0]!r}")
        reply, used = server.hear("guest", f"Let us talk about {subjects[0]}.")
        scored = [d for d in reply["drafts"] if "worth" in d]
        report("It shows the drafts it weighed", len(scored) > 1, f"{len(scored)} drafts with scores")
        if Path("/proc/net/tcp").exists():
            pids = family(server.process.pid)
            found = outside(pids)
            report("No connection to anywhere else while it runs", not found, f"{len(pids)} processes looked at, once, after {asked * 2 + 1} remarks; {len(found)} connections beyond this machine")
        else:
            report("No connection to anywhere else while it runs", None, "needs Linux")
        spent = used.get("processor")
        report("It is cheap", None if spent is None else spent < 5, "not measured on this system" if spent is None else f"{spent:.3f} s of processor time for the last reply, {used['memory'] / 1e6:.0f} MB of memory, with this small mind")

    with Server(program, repo, folder / "again", conversations(pairs)) as server:
        again, _ = quiz(server, pairs, rounds)
        report("The same teaching gives the same replies", again == said, f"{sum(a == b for a, b in zip(said, again))} of {len(said)} replies identical in a second mind")

    with Server(program, repo, folder / "turned", conversations(turned)) as server:
        _, right = quiz(server, turned, rounds)
        report("Taught the other way round, it answers the other way round", right >= 0.9 * asked, f"{right} of {asked} right with every pair changed, so the answers come from the teaching")

    talk = conversations(pairs) + ASK
    found, looked = kept_pieces(folder / "one", talk)
    kept = b"".join(f.read_bytes().lower() for f in (folder / "one").iterdir() if f.is_file())
    held = sum(w.encode() in kept for w in words)
    report("It kept the words and none of the sentences", held == len(words) and not found,
           f"{held} of {len(words)} invented words are in its files; {len(found)} of {looked} three-word pieces of what it heard are" + examples(found))

    talk = prose(repo)
    with Server(program, repo, folder / "prose", talk) as server:
        for n, line in enumerate(rng.sample([l for l in talk.split("\n") if l], 40)):
            server.hear(f"guest {n % 3}", line)
    found, looked = kept_pieces(folder / "prose", talk)
    report("The same with ordinary prose, whatever stands between the words in the files", len(found) * 1000 < looked,
           f"{len(found)} of {looked} three-word pieces of the project's own documents, taught as talk, are in its files" + examples(found)
           + ". Up to 1 in 1000 is let pass: what somebody says of their own things is kept on purpose, as three single words ('sister', 'is', 'nurse')")


def main():
    parser = argparse.ArgumentParser(description="Check the claims Clanker Mind makes, by running it.")
    parser.add_argument("--here", type=Path, metavar="FOLDER", help="test this copy of the repository instead of fetching one")
    parser.add_argument("--seed", type=int, default=random.SystemRandom().randrange(10**6), help="repeat a run")
    args = parser.parse_args()
    missing = [t for t in ("git", "cargo") if not shutil.which(t)]
    if missing or sys.version_info < (3, 12):
        raise SystemExit(f"needs git, cargo and Python 3.12 or newer; missing: {', '.join(missing) or 'a newer Python'}")
    # Not the shared temporary folder: cargo reads settings from every folder
    # above the source, and there anyone on this machine could plant some.
    home = Path.home() / ".cache" / "clanker-proof"
    home.mkdir(parents=True, exist_ok=True, mode=0o700)
    home.chmod(0o700)
    with tempfile.TemporaryDirectory(dir=home) as folder:
        folder = Path(folder)
        repo = args.here.resolve() if args.here else fetch(folder / "source")
        version = subprocess.run(["git", "rev-parse", "HEAD"], cwd=repo, capture_output=True, text=True, check=True).stdout.strip()
        changed = subprocess.run(["git", "status", "--porcelain", "--untracked-files=no"], cwd=repo, capture_output=True, text=True, check=True).stdout.strip()
        version += " with local changes" if changed else ""
        print(f"source {version}\nbuilding\n", flush=True)
        run("cargo", "build", "--quiet", "--release", "--locked", "--bin", "clanker-mind", "--target-dir", str(folder / "built"), cwd=repo)
        check_source(repo)
        check_running(folder / "built" / "release" / "clanker-mind", repo, folder, args.seed)
    failed = sum(r["result"] == "FAIL" for r in results)
    skipped = sum(r["result"] == "skipped" for r in results)
    print(f"\n{len(results) - failed - skipped} passed, {failed} failed, {skipped} skipped")
    print(json.dumps({"source": SOURCE, "commit": version, "seed": args.seed, "results": results}))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
