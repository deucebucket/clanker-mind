#!/usr/bin/env bash
# Put a commit of this repository in service on the machine this runs on.
#   deploy.sh            the newest main, if it follows on from what is running
#   deploy.sh COMMIT     that commit
#   deploy.sh install    put these scripts in $CLANKER_HOME/bin, to be run there
#
# Run it from bin. What a commit brings is then only ever run inside a
# container; a change to these scripts waits until somebody installs it.
#
# The new version first answers with a copy of the mind. Only then is the mind
# copied for safekeeping and the server changed over. If it does not come up,
# the version before it is put back. What visitors taught is kept throughout.
#
# Expects in $CLANKER_HOME (default ~/clanker): `site`, a clone of this
# repository; `data`, the mind; and `site.env`, with SPACE_HOST, OWNER_AT and
# VISITOR_ADDRESS as the Dockerfile describes them, and LISTEN_ON, the address
# the proxy and the owner connect to. It is served there and on this machine,
# and nowhere else: whoever can reach it directly can ask for the owner's key.
set -euo pipefail
home="${CLANKER_HOME:-$HOME/clanker}"
name="${CLANKER_SERVER:-clanker-mind}"
memory="${CLANKER_MEMORY:-3g}"
safe=(--read-only --tmpfs /tmp --cap-drop ALL --security-opt no-new-privileges
  --pids-limit 256 --cpus 2 --memory "$memory" --memory-swap "$memory" --env-file "$home/site.env")

tools="$(dirname "$(realpath "$0")")"
if [ "${1:-}" = install ]; then
  mkdir -p "$home/bin"
  install -m 755 "$tools"/{deploy,assemble,snapshots}.sh "$home/bin/"
  exit 0
fi
[ "$tools" = "$home/bin" ] || { echo "install it first: $0 install" >&2; exit 1; }
listen="$(sed -n 's/^LISTEN_ON=//p' "$home/site.env")"
ports=(-p 127.0.0.1:7860:7860 ${listen:+-p "$listen:7860:7860"})

exec 9>"$home/.deploy.lock"
flock -n 9 || { echo "another one is under way"; exit 0; }
cd "$home/site"
git fetch -q origin
want="$(git rev-parse "${1:-origin/main}^{commit}")"
have="$(cat "$home/deployed" 2>/dev/null || true)"
if [ "$want" = "$have" ]; then
  # Its address may not have been there yet when this machine started.
  [ "$(docker inspect -f '{{.State.Running}}' "$name")" = true ] || docker start "$name"
  exit 0
fi
if [ -z "${1:-}" ]; then
  [ "$want" != "$(cat "$home/refused" 2>/dev/null || true)" ] || exit 0
  if [ -n "$have" ] && ! git merge-base --is-ancestor "$have" "$want"; then
    echo "main does not contain what is running (${have:0:8}): nothing was changed"
    exit 0
  fi
fi

host="$(sed -n 's/^SPACE_HOST=\([^,]*\).*/\1/p' "$home/site.env")"
ask() { curl -sf -m 60 -H "Host: $host" -H "X-Clanker: 1" -H "X-Clanker-Key: 0000000000000000" "${@:2}" "http://127.0.0.1:$1"; }

record_deployment() {
  local next
  next="$(mktemp "$home/.deployed.XXXXXX")"
  printf '%s\n' "$want" > "$next"
  mv -f "$next" "$home/deployed"
}

# Root documentation is outside the build context. space/README.md is
# inside it. Compare both trees including mode changes and submodules,
# independent of rename detection or which commits the timer missed.
same_service() {
  local live image previous latest
  [[ "$have" =~ ^[a-f0-9]{40}$ ]] || return 1
  [ "$(git rev-parse HEAD)" = "$have" ] || return 1
  git diff --quiet --no-ext-diff --no-renames --ignore-submodules=none "$have" "$want" -- \
    . ':(top,exclude,literal)README.md' ':(top,exclude)docs/**' || return 1
  live="$(docker inspect -f '{{.State.Running}} {{.Image}}' "$name")" || return 1
  image="${live#true }"
  [[ "$live" = "true $image" && "$image" =~ ^sha256:[0-9a-f]{64}$ ]] || return 1
  previous="$(docker image inspect -f '{{.Id}}' "$name:${have:0:12}")" || return 1
  latest="$(docker image inspect -f '{{.Id}}' "$name:latest")" || return 1
  [ "$previous" = "$image" ] && [ "$latest" = "$image" ] || return 1
  ask 7860/state -m 5 >/dev/null || return 1
  # Retain the matching tag for the next comparison and manual rollback.
  docker tag "$image" "$name:${want:0:12}" || return 1
}

if [ -z "${1:-}" ] && same_service; then
  git checkout -q --detach "$want"
  record_deployment
  echo "${want:0:8} keeps the running mind"
  exit 0
fi

work="$(mktemp -d "$home/.deploy.XXXXXX")"
clean() { docker rm -f "$name-trial" >/dev/null 2>&1 || true; rm -rf "$work"; }
trap clean EXIT
refuse() { echo "$want" > "$home/refused"; echo "${want:0:8} was refused: $1" >&2; exit 1; }

git checkout -q --detach "$want"
git submodule update -q --init -- clanker
CLANKER_SOURCE="$PWD" "$tools/assemble.sh" "$work/build"
# A link in a commit could bring files of this machine into the image.
links="$(find space crates Cargo.toml Cargo.lock clanker/engine "$work/build" -type l)" || refuse "its files cannot be checked"
[ -z "$links" ] || refuse "it has symbolic links in it"
docker build -q -t "$name:${want:0:12}" "$work/build" >/dev/null || refuse "it does not build"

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
  docker run -d --name "$name" --restart unless-stopped "${safe[@]}" "${ports[@]}" -v "$home/data:/data" "$name:latest" >/dev/null
  up 7860
}
"$tools/snapshots.sh" keep "before-${want:0:8}"
docker tag "$name:latest" "$name:previous" 2>/dev/null || true
docker tag "$name:${want:0:12}" "$name:latest"
docker stop -t 30 "$name" >/dev/null 2>&1 || true
if ! serve; then
  docker tag "$name:previous" "$name:latest"
  serve || echo "the version before it does not start either" >&2
  refuse "it did not come up in service"
fi
record_deployment
echo "${want:0:8} is in service"
