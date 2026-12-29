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
# Never label an old live build as a new deployment.
[[ $(ssh "${ssh_args[@]}" "cat $site_dir/deployed") == "$source" ]] || exit 0
tmp=$(mktemp -d)
job=$(ssh "${ssh_args[@]}" "cd $capture && mktemp -d readme.XXXXXXXX")
[[ $job =~ ^readme\.[a-zA-Z0-9]{8}$ ]] || exit 1
trap 'rm -rf -- "$tmp"; ssh "${ssh_args[@]}" "cd $capture && rm -rf -- $job"' EXIT
git show "$source:tools/readme_screenshots.py" | ssh "${ssh_args[@]}" "cat > $capture/$job/capture.py"
ssh "${ssh_args[@]}" "cd $capture/$job && systemd-run --user --scope -q -p CPUWeight=idle -p CPUQuota=150% -p MemoryMax=1800M nice -n19 ionice -c3 bash -s" <<'REMOTE'
set -euo pipefail
export FONTCONFIG_FILE="$PWD/../fonts.conf" LD_LIBRARY_PATH="$PWD/../libs/usr/lib/x86_64-linux-gnu"
../ui-env/bin/python capture.py --out docs
REMOTE
[[ $(ssh "${ssh_args[@]}" "cat $site_dir/deployed") == "$source" ]] || exit 0
export GIT_INDEX_FILE="$tmp/images-index"
git read-tree --empty
for name in chat phone about word-trace flow; do
    case "$name" in
        chat|phone|flow) git show "$source:docs/$name.png" >"$tmp/$name.png" ;;
        *) ssh "${ssh_args[@]}" "cat $capture/$job/docs/$name.png" >"$tmp/$name.png" ;;
    esac
    [[ $(head -c8 "$tmp/$name.png" | od -An -tx1 | tr -d ' ') == 89504e470d0a1a0a ]]
    git update-index --add --cacheinfo 100644,"$(git hash-object -w "$tmp/$name.png")",$name.png
done
git update-index --add --cacheinfo 100644,"$(echo "$source" | git hash-object -w --stdin)",SOURCE
chat=$(git show "$source:docs/CHAT_VERSION")
site=$(ssh "${ssh_args[@]}" "cat $capture/$job/docs/SITE_VERSION")
git update-index --add --cacheinfo 100644,"$(echo "$chat" | git hash-object -w --stdin)",CHAT_VERSION
git update-index --add --cacheinfo 100644,"$(echo "$site" | git hash-object -w --stdin)",SITE_VERSION
if [[ $chat != "$site" ]]; then
    echo "Live conversation refresh due. Chat $chat, site $site." >&2
fi
commit=$(git commit-tree "$(git write-tree)" -p "$parent" -m "Capture screens for $source")
git push "$remote" "$commit:$images"
