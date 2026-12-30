"""Check archived trial tags and branch tips without changing refs or files."""
import argparse
from pathlib import Path
import subprocess
import sys


def audit(rows, remote, local, extra, ancestors):
    errors = []
    tracked = set(extra)
    saved = set()
    names = set()
    if not rows:
        errors.append("Empty archive index")
    for row in rows:
        sha, branch, tag = row.split()
        if tag in names or not tag.startswith("archive/"):
            errors.append(f"Invalid or duplicate tag {tag}")
        names.add(tag)
        tracked.add(branch)
        if remote.get(f"refs/tags/{tag}^{{}}") != sha:
            errors.append(f"Missing or changed annotated tag {tag}")
        else:
            saved.add(sha)
    if "refs/heads/main" in remote:
        saved.add(remote["refs/heads/main"])
    saved.update(ancestors(saved))
    for refs in (remote, local):
        tracked.update(r.removeprefix("refs/heads/") for r in refs
                       if r.startswith("refs/heads/experiment/"))
    for branch in sorted(tracked):
        ref = f"refs/heads/{branch}"
        if branch in extra and ref not in local and ref not in remote:
            errors.append(f"Unknown branch {branch}")
        for where, refs in (("remote", remote), ("local", local)):
            if ref in refs and refs[ref] not in saved:
                errors.append(f"Unarchived {where} tip {branch} {refs[ref]}")
    return errors


def refs(*args):
    output = subprocess.check_output(["git", *args], text=True)
    return {ref: sha for sha, ref in (line.split() for line in output.splitlines())}


def ancestors(commits):
    # A shallow clone may lack evidence. In that case report uncovered tips.
    roots = [sha for sha in commits if subprocess.run(
        ["git", "--no-replace-objects", "cat-file", "-e", sha + "^{commit}"],
        stderr=subprocess.DEVNULL).returncode == 0]
    if not roots:
        return set()
    return set(subprocess.check_output(
        ["git", "--no-replace-objects", "rev-list", *roots], text=True).splitlines())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("branches", nargs="*", help="Additional branch names to check")
    parser.add_argument("--remote", default="origin")
    args = parser.parse_args()
    index = Path(__file__).resolve().parents[1] / "docs" / "trial-tags.tsv"
    rows = index.read_text().splitlines()
    remote = refs("ls-remote", "--heads", "--tags", "--", args.remote)
    local = refs("for-each-ref", "--format=%(objectname) %(refname)", "refs/heads/")
    errors = audit(rows, remote, local, args.branches, ancestors)
    if errors:
        print(*errors, sep="\n", file=sys.stderr)
        return 1
    print(f"Verified {len(rows)} published tags and covered trial tips.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
