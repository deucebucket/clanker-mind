#!/usr/bin/env python3
"""Offline integration checks for the documentation-only deploy fast path.

Run from a checkout with Python 3 and git available. Every case uses a fresh
temporary CLANKER_HOME, a local bare Git origin, and PATH mocks for Docker,
curl, and sleep. No real container or network request is made.
"""
from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
DEPLOY = ROOT / "space" / "deploy.sh"


def git(cwd: Path, *args: str) -> str:
    return subprocess.run(["git", *args], cwd=cwd, text=True, capture_output=True,
                          check=True).stdout.strip()


def write_executable(path: Path, body: str) -> None:
    path.write_text(body)
    path.chmod(0o755)


class Case:
    def __init__(self, root: Path, *, assembling: str = "abort"):
        self.root = root
        self.home = root / "home"
        self.home.mkdir()
        self.origin = root / "origin.git"
        self.seed = root / "seed"
        self.site = self.home / "site"
        self.bin = root / "mock-bin"
        self.bin.mkdir()
        self.home.joinpath("bin").mkdir()
        self.home.joinpath("data").mkdir()
        (self.home / "data" / "mind.words").write_text("private synthetic weights\n")
        (self.home / "site.env").write_text(
            "SPACE_HOST=clanker.example.test\nOWNER_AT=owner.example.test\n"
            "VISITOR_ADDRESS=CF-Connecting-IP\nLISTEN_ON=127.0.0.1\n"
        )
        subprocess.run(["git", "init", "--bare", "--initial-branch=main", str(self.origin)],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.seed.mkdir()
        git(self.seed, "init", "--initial-branch=main")
        git(self.seed, "config", "user.name", "Offline deploy harness")
        git(self.seed, "config", "user.email", "offline@example.invalid")
        self._fixture_tree()
        self._commit("fixture base")
        self.older = git(self.seed, "rev-parse", "HEAD")
        (self.seed / "docs" / "baseline.md").write_text("base documentation\n")
        self._commit("deployed baseline")
        self.base = git(self.seed, "rev-parse", "HEAD")
        git(self.seed, "remote", "add", "origin", str(self.origin))
        git(self.seed, "push", "-u", "origin", "main")
        subprocess.run(["git", "clone", str(self.origin), str(self.site)], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        git(self.site, "config", "user.name", "Offline deploy harness")
        git(self.site, "config", "user.email", "offline@example.invalid")
        (self.home / "deployed").write_text(self.base + "\n")
        installed = self.home / "bin" / "deploy.sh"
        shutil.copyfile(DEPLOY, installed)
        installed.chmod(0o755)
        self.assemble_marker = root / "assemble.marker"
        if assembling == "abort":
            write_executable(self.home / "bin" / "assemble.sh", "#!/bin/sh\n"
                             "echo assemble > \"$ASSEMBLE_MARKER\"\nexit 91\n")
        else:
            write_executable(self.home / "bin" / "assemble.sh", "#!/bin/sh\n"
                             "echo assemble > \"$ASSEMBLE_MARKER\"\n"
                             "mkdir -p \"$1\"/build-placeholder\nexit 0\n")
        write_executable(self.home / "bin" / "snapshots.sh", "#!/bin/sh\nexit 0\n")
        self._mock_tools()
        (self.root / "calls.docker").write_text("")
        (self.root / "calls.curl").write_text("")
        self.env = os.environ.copy()
        self.env.update({
            "CLANKER_HOME": str(self.home),
            "PATH": str(self.bin) + os.pathsep + self.env.get("PATH", ""),
            "DOCKER_LOG": str(self.root / "calls.docker"),
            "CURL_LOG": str(self.root / "calls.curl"),
            "CURL_COUNT": str(self.root / "curl-count"),
            "ASSEMBLE_MARKER": str(self.assemble_marker),
            "RUNNING": "true",
            "RUNNING_IMAGE": "sha256:" + "a" * 64,
            "CANDIDATE_ID": "sha256:" + "a" * 64,
            "LATEST_ID": "sha256:" + "a" * 64,
            "CURL_MAIN_FAILS": "0",
        })

    def _fixture_tree(self):
        files = {
            "README.md": "root readme\n",
            "docs/guide.md": "guide\n",
            "docs/retired.md": "old page\n",
            "space/Dockerfile": "FROM scratch\n",
            "space/README.md": "container docs\n",
            "Cargo.toml": "[workspace]\n",
            "Cargo.lock": "# lock fixture\n",
            "clanker/engine/placeholder.py": "# fixture\n",
            "crates/placeholder.rs": "// fixture\n",
        }
        for rel, content in files.items():
            path = self.seed / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)

    def _commit(self, message: str) -> None:
        git(self.seed, "add", "-A")
        git(self.seed, "commit", "-m", message)

    def commit(self, message: str, changes: dict[str, str | None], *, push: bool = True) -> str:
        for rel, content in changes.items():
            path = self.seed / rel
            if content is None:
                if path.exists():
                    path.unlink()
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content)
        self._commit(message)
        sha = git(self.seed, "rev-parse", "HEAD")
        if push:
            git(self.seed, "push", "origin", "main")
        return sha

    def rename(self, old: str, new: str, content: str, message: str) -> str:
        (self.seed / old).rename(self.seed / new)
        (self.seed / new).write_text(content)
        self._commit(message)
        git(self.seed, "push", "origin", "main")
        return git(self.seed, "rev-parse", "HEAD")

    def _mock_tools(self):
        write_executable(self.bin / "docker", r'''#!/usr/bin/env python3
import json, os, sys
a=sys.argv[1:]
with open(os.environ["DOCKER_LOG"], "a") as f: f.write(json.dumps(a)+"\n")
if len(a) >= 3 and a[0] == "inspect" and a[1] == "-f":
    if a[2] == "{{.State.Running}}": print(os.environ.get("RUNNING", "false"))
    elif a[2] == "{{.State.Running}} {{.Image}}":
        print(os.environ.get("RUNNING", "false")+" "+os.environ.get("RUNNING_IMAGE", "sha256:missing"))
    sys.exit(0)
if len(a) >= 4 and a[:2] == ["image", "inspect"] and a[2] == "-f":
    image=a[-1]
    if image.endswith(":latest"): print(os.environ.get("LATEST_ID", "sha256:missing"))
    else: print(os.environ.get("CANDIDATE_ID", "sha256:missing"))
sys.exit(0)
''')
        write_executable(self.bin / "curl", r'''#!/usr/bin/env python3
import json, os, sys
a=sys.argv[1:]
with open(os.environ["CURL_LOG"], "a") as f: f.write(json.dumps(a)+"\n")
url=a[-1] if a else ""
if url.endswith("/state") and ":7860/" in url:
    count_path=os.environ["CURL_COUNT"]
    try: count=int(open(count_path).read())+1
    except FileNotFoundError: count=1
    open(count_path,"w").write(str(count))
    if count <= int(os.environ.get("CURL_MAIN_FAILS", "0")): sys.exit(22)
if url.endswith("/state"): print('{"ok":true}')
elif url.endswith("/hear"): print('{"said":{}}')
else: print("ok")
''')
        write_executable(self.bin / "sleep", "#!/bin/sh\nexit 0\n")

    def run(self, *args: str, env: dict[str, str] | None = None) -> subprocess.CompletedProcess:
        settings = self.env.copy()
        if env:
            settings.update(env)
        return subprocess.run([str(self.home / "bin" / "deploy.sh"), *args], env=settings,
                              cwd=self.home, text=True, capture_output=True, timeout=30)

    def docker_calls(self) -> list[list[str]]:
        path = self.root / "calls.docker"
        return [json.loads(line) for line in path.read_text().splitlines()]

    def curl_calls(self) -> list[list[str]]:
        path = self.root / "calls.curl"
        return [json.loads(line) for line in path.read_text().splitlines()]


def assert_slow(case: Case, result: subprocess.CompletedProcess, label: str) -> None:
    assert result.returncode != 0, f"{label}: expected assemble marker to abort slow path"
    assert case.assemble_marker.exists(), f"{label}: expected slow path to reach assemble"


def assert_shortcut(case: Case, result: subprocess.CompletedProcess, wanted: str, label: str) -> None:
    assert result.returncode == 0, f"{label}: {result.stderr}"
    assert not case.assemble_marker.exists(), f"{label}: docs-only path built an image"
    assert (case.home / "deployed").read_text().strip() == wanted, f"{label}: deployed pointer did not advance"
    assert git(case.site, "rev-parse", "HEAD") == wanted, f"{label}: site HEAD did not follow deployed pointer"
    calls = case.docker_calls()
    wanted_id = case.env["CANDIDATE_ID"]
    old_tag = f"clanker-mind:{case.base[:12]}"
    assert ["inspect", "-f", "{{.State.Running}} {{.Image}}", "clanker-mind"] in calls, \
        f"{label}: missing running-container image check"
    inspect_images = [c[-1] for c in calls if c[:3] == ["image", "inspect", "-f"]]
    assert old_tag in inspect_images and "clanker-mind:latest" in inspect_images, \
        f"{label}: must inspect old deployed image and latest separately"
    new_tag = f"clanker-mind:{wanted[:12]}"
    assert ["tag", wanted_id, new_tag] in calls, f"{label}: image ID was not tagged with accepted commit"
    assert not any(c and c[0] in {"stop", "run", "start"} for c in calls), \
        f"{label}: docs shortcut changed the running container"
    curls = case.curl_calls()
    assert any(c and c[-1].endswith(":7860/state") for c in curls), f"{label}: missing /state verification"


def test_no_change() -> None:
    with tempfile.TemporaryDirectory(prefix="deploy-docs-noop-") as raw:
        case = Case(Path(raw))
        result = case.run()
        assert result.returncode == 0
        assert not case.assemble_marker.exists()
        assert not any(c and c[0] in {"stop", "run", "start"} for c in case.docker_calls())


def test_docs_case(name: str, mutate) -> None:
    with tempfile.TemporaryDirectory(prefix="deploy-docs-fast-") as raw:
        case = Case(Path(raw))
        wanted = mutate(case)
        result = case.run()
        assert_shortcut(case, result, wanted, name)


def test_slow_case(name: str, mutate, *, have: str | None = "base", env: dict[str, str] | None = None) -> None:
    with tempfile.TemporaryDirectory(prefix="deploy-docs-slow-") as raw:
        case = Case(Path(raw))
        if mutate:
            mutate(case)
        if have is None:
            (case.home / "deployed").unlink(missing_ok=True)
        elif have == "older":
            (case.home / "deployed").write_text(case.older + "\n")
        result = case.run(env=env)
        assert_slow(case, result, name)


def test_rollback() -> None:
    with tempfile.TemporaryDirectory(prefix="deploy-docs-rollback-") as raw:
        case = Case(Path(raw), assembling="complete")
        wanted = case.commit("application change", {"crates/placeholder.rs": "// new app\n"})
        result = case.run(env={"CURL_MAIN_FAILS": "60"})
        assert result.returncode != 0, "rollback fixture should refuse the failed new service"
        assert (case.home / "deployed").read_text().strip() == case.base
        calls = case.docker_calls()
        assert ["tag", "clanker-mind:previous", "clanker-mind:latest"] in calls, \
            "failed service did not restore the previous image tag"
        assert sum(1 for c in calls if c and c[0] == "run" and "clanker-mind" in c) >= 2, \
            "expected new service attempt and rollback service attempt"
        assert (case.home / "refused").read_text().strip() == wanted, "failed commit not recorded as refused"


def test_manual_rollback() -> None:
    with tempfile.TemporaryDirectory(prefix="deploy-docs-manual-rollback-") as raw:
        case = Case(Path(raw))
        # An explicit older commit must take the ordinary deployment path.
        result = case.run(case.older)
        assert_slow(case, result, "explicit manual rollback")


def main() -> None:
    # Healthy documentation-only commits: root README, docs subtree, a series,
    # a same-subtree rename, and a deletion are all accepted without a restart.
    test_docs_case("root README", lambda c: c.commit("root docs", {"README.md": "new readme\n"}))
    test_docs_case("docs subtree", lambda c: c.commit("nested docs", {"docs/guide.md": "updated\n"}))

    def several(c: Case) -> str:
        c.commit("first docs", {"docs/guide.md": "step one\n"})
        return c.commit("second docs", {"README.md": "step two\n"})
    test_docs_case("multiple docs commits", several)
    test_docs_case("docs rename", lambda c: c.rename("docs/guide.md", "docs/guide-old.md", "archived\n", "move docs"))
    test_docs_case("docs deletion", lambda c: c.commit("remove retired page", {"docs/retired.md": None}))
    test_no_change()

    # Changes outside the approved documentation paths, or unverifiable source
    # state, must continue to the slow path (the assemble stub stops it safely).
    test_slow_case("mixed documentation and source", lambda c: c.commit("mixed", {
        "README.md": "docs changed\n", "crates/placeholder.rs": "// changed\n"}))
    test_slow_case("root README rename outside allowed path",
                   lambda c: c.rename("README.md", "README-archive.md", "archived\n", "rename root docs"))
    test_slow_case("source only", lambda c: c.commit("engine change", {"crates/placeholder.rs": "// changed\n"}))
    test_slow_case("stale deployed pointer", lambda c: c.commit("docs after baseline", {"docs/guide.md": "new\n"}), have="older")
    test_slow_case("missing deployed pointer", lambda c: c.commit("docs with no record", {"README.md": "new\n"}), have=None)
    test_slow_case("running service unhealthy", lambda c: c.commit("docs", {"README.md": "new\n"}),
                   env={"RUNNING": "false"})
    test_slow_case("running source image mismatch", lambda c: c.commit("docs", {"README.md": "new\n"}),
                   env={"RUNNING_IMAGE": "sha256:" + "b" * 64})
    test_slow_case("latest tag mismatch", lambda c: c.commit("docs", {"README.md": "new\n"}),
                   env={"LATEST_ID": "sha256:" + "b" * 64})
    test_slow_case("state endpoint unhealthy", lambda c: c.commit("docs", {"README.md": "new\n"}),
                   env={"CURL_MAIN_FAILS": "1"})
    test_slow_case("container readme", lambda c: c.commit("shipped doc", {"space/README.md": "in image"}))
    test_slow_case("move source into docs",
                   lambda c: c.rename("crates/placeholder.rs", "docs/moved.rs", "// fixture\n", "move"))
    test_slow_case("missing deployed image", lambda c: c.commit("docs", {"README.md": "new"}),
                   env={"CANDIDATE_ID": ""})
    test_slow_case("unexpected image id", lambda c: c.commit("docs", {"docs/guide.md": "new"}),
                   env=dict.fromkeys(("CANDIDATE_ID","LATEST_ID","RUNNING_IMAGE"), "sha256:"))
    with tempfile.TemporaryDirectory(prefix="deploy-docs-series-") as raw:
        case = Case(Path(raw))
        for i in range(3):
            wanted = case.commit("next", {"docs/guide.md":str(i)})
            assert_shortcut(case, case.run(), wanted, "consecutive docs updates")
            case.base = wanted
            (case.root / "calls.docker").write_text("")
            (case.root / "calls.curl").write_text("")
    test_rollback()
    test_manual_rollback()
    print("offline deploy-doc integration cases passed")


if __name__ == "__main__":
    main()
