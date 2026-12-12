#!/bin/sh
# Fetch the apps next to this crate, each at the commit scripts/apps.lock pins, so Patina builds
# against versions it was tested with. PATINA_APPS=tips takes each branch's newest commit instead:
# what the next scripts/update-apps.sh would pin.
# Cargo cannot do this itself: it does not read the SHA-256 repositories Redline and Patina
# are kept in, and a SHA-256 repository cannot hold a SHA-1 one as a submodule.
# A folder that is already in apps/ is left alone, so a checkout you work in is never touched.
set -e
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$root/apps"

fetch() {
  name="$1"; url="$2"; branch="$3"; commit="$4"
  if [ -e "$root/apps/$name" ]; then
    echo "apps/$name is already there: left alone"
    return
  fi
  git clone --quiet --branch "$branch" "$url" "$root/apps/$name"
  if [ "${PATINA_APPS:-pinned}" != "tips" ]; then
    git -C "$root/apps/$name" checkout --quiet --detach "$commit"
  fi
  echo "apps/$name: $branch at $(git -C "$root/apps/$name" rev-parse --short HEAD)"
}

grep -v '^#' "$root/scripts/apps.lock" | while read -r name url branch commit; do
  [ -n "$name" ] && fetch "$name" "$url" "$branch" "$commit"
done
