#!/bin/sh
# Pin every app in scripts/apps.lock to its branch's newest commit. Then:
#   rm -rf apps && sh scripts/fetch-apps.sh && python3 scripts/app_versions.py && cargo update -w
# and commit scripts/apps.lock, Cargo.toml and Cargo.lock together, so CI tests what is pinned.
set -e
root="$(cd "$(dirname "$0")/.." && pwd)"
lock="$root/scripts/apps.lock"
tmp="$lock.new"
: > "$tmp"
while IFS= read -r line; do
  case "$line" in
    "#"* | "") echo "$line" >> "$tmp"; continue ;;
  esac
  set -- $line
  name="$1"; url="$2"; branch="$3"; old="$4"
  new="$(git ls-remote "$url" "refs/heads/$branch" | cut -f1)"
  [ -n "$new" ] || { echo "$name: no branch $branch at $url" >&2; rm -f "$tmp"; exit 1; }
  printf '%-10s %-43s %-13s %s\n' "$name" "$url" "$branch" "$new" >> "$tmp"
  [ "$old" = "$new" ] || echo "$name: $(echo "$old" | cut -c1-10) → $(echo "$new" | cut -c1-10)"
done < "$lock"
mv "$tmp" "$lock"
