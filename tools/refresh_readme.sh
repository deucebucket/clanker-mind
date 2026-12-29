#!/usr/bin/env bash
# Installed on the coordinator. Run the browser only on the configured worker. Never post messages on a timer.
set -euo pipefail
export GIT_TERMINAL_PROMPT=0
cd "${CLANKER_REPO:?Set the local repository path}"
worker=${CLANKER_WORKER:?Set the worker SSH alias}
site_dir=${CLANKER_SITE_DIR:?Set the remote deployment directory}
capture=${CLANKER_CAPTURE_DIR:?Set the remote browser workspace}
[[ $worker =~ ^[a-zA-Z0-9][a-zA-Z0-9._-]*$ ]] || exit 1
for path in "$site_dir" "$capture"; do
    [[ $path =~ ^/[a-zA-Z0-9_./-]+$ && $path != / && $path != *..* ]] || exit 1
done
remote=origin
images=refs/heads/readme-screenshots
ref=refs/clanker-screenshots
ssh_args=(-o BatchMode=yes -o ConnectTimeout=10 "$worker")
git fetch -q --no-write-fetch-head --no-tags --no-recurse-submodules "$remote" \
    "+refs/heads/main:$ref/main" "+$images:$ref/images"
source=$(git rev-parse "$ref/main")
parent=$(git rev-parse "$ref/images")
if [[ $(git show "$parent:SOURCE" 2>/dev/null || :) == "$source" ]]; then exit 0; fi
engine=$(git rev-parse "$source:clanker")
if ! git -C clanker cat-file -e "$engine^{commit}" 2>/dev/null; then
    git -C clanker fetch --no-write-fetch-head --no-tags origin "$engine"
fi
tmp=$(mktemp -d)
job=$(ssh "${ssh_args[@]}" "cd $capture && mktemp -d readme.XXXXXXXX")
[[ $job =~ ^readme\.[a-zA-Z0-9]{8}$ ]] || exit 1
trap 'rm -rf -- "$tmp"; ssh "${ssh_args[@]}" "cd $capture && rm -rf -- $job"' EXIT
git archive "$source" Cargo.toml Cargo.lock crates tools | ssh "${ssh_args[@]}" "cd $capture/$job && tar xf -"
git -C clanker archive --prefix=clanker/ "$engine" | ssh "${ssh_args[@]}" "cd $capture/$job && tar xf -"
ssh "${ssh_args[@]}" "cd $capture/$job && systemd-run --user --scope -q -p CPUWeight=idle -p CPUQuota=150% -p MemoryMax=3500M nice -n19 ionice -c3 bash -s" <<'REMOTE'
set -euo pipefail
mkdir -p docs
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --offline --locked --release --bin clanker-mind -j1
export FONTCONFIG_FILE="$PWD/../fonts.conf" LD_LIBRARY_PATH="$PWD/../libs/usr/lib/x86_64-linux-gnu"
../ui-env/bin/python tools/check_about.py
../ui-env/bin/python tools/readme_screenshots.py
REMOTE
export GIT_INDEX_FILE="$tmp/images-index"
git read-tree --empty
for name in chat phone about word-trace flow; do
    ssh "${ssh_args[@]}" "cat $capture/$job/docs/$name.png" >"$tmp/$name.png"
    [[ $(head -c8 "$tmp/$name.png" | od -An -tx1 | tr -d ' ') == 89504e470d0a1a0a ]]
    git update-index --add --cacheinfo 100644,"$(git hash-object -w "$tmp/$name.png")",$name.png
done
git update-index --add --cacheinfo 100644,"$(echo "$source" | git hash-object -w --stdin)",SOURCE
commit=$(git commit-tree "$(git write-tree)" -p "$parent" -m "Capture screens for $source")
git push "$remote" "$commit:$images"
