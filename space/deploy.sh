#!/usr/bin/env bash
# Put a commit of this repository in service on the machine this runs on.
#   deploy.sh            the newest main, if it follows on from what is running
#   deploy.sh COMMIT     that commit
#
# The new version first answers with a copy of the mind. Only then is the mind
# copied for safekeeping and the server changed over. If it does not come up,
# the version before it is put back. What visitors taught is kept throughout.
#
# Expects in $CLANKER_HOME (default ~/clanker): `site`, a clone of this
# repository; `data`, the mind; and `site.env`, with SPACE_HOST, OWNER_AT and
# VISITOR_ADDRESS as the Dockerfile describes them.
set -euo pipefail
home="${CLANKER_HOME:-$HOME/clanker}"
name="${CLANKER_SERVER:-clanker-mind}"
memory="${CLANKER_MEMORY:-3g}"
safe=(--read-only --tmpfs /tmp --cap-drop ALL --security-opt no-new-privileges
  --pids-limit 256 --cpus 2 --memory "$memory" --env-file "$home/site.env")

exec 9>"$home/.deploy.lock"
flock -n 9 || { echo "another one is under way"; exit 0; }
cd "$home/site"
git fetch -q origin
want="$(git rev-parse "${1:-origin/main}^{commit}")"
have="$(cat "$home/deployed" 2>/dev/null || true)"
[ "$want" != "$have" ] || exit 0
if [ -z "${1:-}" ]; then
  [ "$want" != "$(cat "$home/refused" 2>/dev/null || true)" ] || exit 0
  if [ -n "$have" ] && ! git merge-base --is-ancestor "$have" "$want"; then
    echo "main does not contain what is running (${have:0:8}): nothing was changed"
    exit 0
  fi
fi

work="$(mktemp -d "$home/.deploy.XXXXXX")"
clean() { docker rm -f "$name-trial" >/dev/null 2>&1 || true; rm -rf "$work"; }
trap clean EXIT
refuse() { echo "$want" > "$home/refused"; echo "${want:0:8} was refused: $1" >&2; exit 1; }

git checkout -q --detach "$want"
git submodule update -q --init
space/assemble.sh "$work/build"
docker build -q -t "$name:${want:0:12}" "$work/build" >/dev/null || refuse "it does not build"

host="$(sed -n 's/^SPACE_HOST=\([^,]*\).*/\1/p' "$home/site.env")"
ask() { curl -sf -m 60 -H "Host: $host" -H "X-Clanker: 1" -H "X-Clanker-Key: 0000000000000000" "${@:2}" "http://127.0.0.1:$1"; }
up() { for _ in $(seq 60); do ask "$1/state" >/dev/null 2>&1 && return; sleep 1; done; return 1; }

mkdir "$work/data"
cp "$home"/data/mind.* "$work/data/"
docker run -d --name "$name-trial" "${safe[@]}" -p 127.0.0.1:7861:7860 -v "$work/data:/data" "$name:${want:0:12}" >/dev/null
up 7861 || refuse "it does not start with this mind"
ask 7861/hear --data-binary $'trial\nmy dog is happy today' | grep -q '"said":{' || refuse "it has no answer"
ask 7861/about >/dev/null || refuse "the About page is missing"
clean

serve() {
  docker rm -f "$name" >/dev/null 2>&1 || true
  docker run -d --name "$name" --restart unless-stopped "${safe[@]}" -p 7860:7860 -v "$home/data:/data" "$name:latest" >/dev/null
  up 7860
}
space/snapshots.sh keep "before-${want:0:8}"
docker tag "$name:latest" "$name:previous" 2>/dev/null || true
docker tag "$name:${want:0:12}" "$name:latest"
docker stop -t 30 "$name" >/dev/null 2>&1 || true
if ! serve; then
  docker tag "$name:previous" "$name:latest"
  serve || echo "the version before it does not start either" >&2
  refuse "it did not come up in service"
fi
echo "$want" > "$home/deployed"
echo "${want:0:8} is in service"
