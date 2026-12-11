#!/bin/sh
# Fetch the three apps next to this crate, each at the branch Patina is built against.
# Cargo cannot do this itself: it does not read the SHA-256 repositories Redline and Patina
# are kept in, and a SHA-256 repository cannot hold a SHA-1 one as a submodule.
# A folder that is already in apps/ is left alone, so a checkout you work in is never touched.
set -e
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$root/apps"

fetch() {
  name="$1"; url="$2"; branch="$3"
  if [ -e "$root/apps/$name" ]; then
    echo "apps/$name is already there: left alone"
    return
  fi
  git clone --quiet --branch "$branch" "$url" "$root/apps/$name"
  echo "apps/$name: $branch at $(git -C "$root/apps/$name" rev-parse --short HEAD)"
}

fetch redline https://github.com/7ucardie/Redline.git main
fetch rustdu https://github.com/7ucardie/RustDU.git patina-embed
fetch hangar https://github.com/7ucardie/hangar.git patina-embed
fetch ignition https://github.com/7ucardie/Ignition.git main
fetch spare https://github.com/7ucardie/Spare.git main
fetch relay https://github.com/7ucardie/Relay.git main
