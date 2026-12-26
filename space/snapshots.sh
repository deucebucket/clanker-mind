#!/usr/bin/env bash
# Keep dated copies of a running mind, and go back to one.
#   snapshots.sh keep [LABEL]   copy the mind as it is now
#   snapshots.sh list           what there is to go back to
#   snapshots.sh back NAME      put that copy in place of the mind
#
# Only the mind goes back: ratings and the log of chats stay as they are.
# The mind replaces its files and never writes into them, so a copy can share
# a file with it until the mind saves that file anew.
set -euo pipefail
home="${CLANKER_HOME:-$HOME/clanker}"
server="${CLANKER_SERVER:-clanker-mind}"
days="${CLANKER_DAYS:-30}"
data="$home/data"
kept="$home/snapshots"
files=(mind.words mind.fresh mind.mind)
# What it was taught from belongs to the mind, if it says.
[ -e "$data/mind.from" ] && files+=(mind.from)

keep() {
  mkdir -p -m 700 "$kept"
  local last name new
  last="$(ls "$kept" | grep -v '^\.' | tail -1 || true)"
  if [ -z "${1:-}" ] && [ -n "$last" ] && same "$kept/$last"; then
    echo "nothing learned since $last"
    return
  fi
  name="$(date -u +%Y-%m-%dT%H%M%S)${1:+-$1}"
  new="$kept/.$name"
  mkdir -m 700 "$new"
  # Held still for a moment, so that the three files belong together.
  local running=""
  if [ "$(docker inspect -f '{{.State.Running}}' "$server" 2>/dev/null)" = true ]; then
    running=yes
    docker pause "$server" >/dev/null
    trap 'docker unpause "$server" >/dev/null' EXIT
  fi
  for f in "${files[@]}"; do ln "$data/$f" "$new/$f"; done
  if [ -n "$running" ]; then
    docker unpause "$server" >/dev/null
    trap - EXIT
  fi
  (cd "$new" && sha256sum "${files[@]}" > sums)
  mv "$new" "$kept/$name"
  echo "kept $name"
  # Days old enough go, except copies that were given a label.
  find "$kept" -mindepth 1 -maxdepth 1 -type d -regextype posix-extended \
    -regex '.*/[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{6}' -mtime "+$days" -exec rm -r {} +
}

same() {
  for f in "${files[@]}"; do cmp -s "$data/$f" "$1/$f" || return 1; done
}

back() {
  local from="$kept/${1:?which one? see: snapshots.sh list}"
  [ -d "$from" ] || { echo "no copy called $1" >&2; exit 1; }
  (cd "$from" && sha256sum --quiet -c sums) || { echo "that copy is damaged, nothing was changed" >&2; exit 1; }
  docker stop "$server" >/dev/null
  keep before-going-back
  rm -f "$data/mind.from"
  cut -c67- "$from/sums" | while read -r f; do
    cp -p "$from/$f" "$data/.$f.back"
    mv "$data/.$f.back" "$data/$f"
  done
  docker start "$server" >/dev/null
  echo "the mind is as it was at $1"
}

case "${1:-}" in
  keep) keep "${2:-}" ;;
  list) for d in "$kept"/*/; do [ -d "$d" ] && printf '%s  %s of new learning\n' "$(basename "$d")" "$(du -h "$d/mind.fresh" | cut -f1)"; done ;;
  back) back "${2:-}" ;;
  *) sed -n '2,5p' "$0"; exit 1 ;;
esac
