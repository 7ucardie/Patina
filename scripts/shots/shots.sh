#!/bin/sh
# The pictures in site/screens/, of Patina on a clean Mac at GitHub: nothing of anyone's own Mac is in them.
#   shots.sh /path/Patina.app /out
# It sets the screen, the dark look and the mouse of the Mac it runs on, so only run it on one like that.
set -eu
patina="$1/Contents/MacOS/patina"
out="$2"
mac=/tmp/shots-mac
mkdir -p "$out"
swiftc -o "$mac" "$(dirname "$0")/mac.swift"
"$mac" screen &
sleep 4

events() { osascript -e "tell application \"System Events\" to $1" >/dev/null; }
events "tell appearance preferences to set dark mode to true"
# Something to show: public repositories, and a browser.
mkdir -p "$HOME/Projects"
for repo in Redline RustDU Hangar Scout Spare Relay; do
  git clone -q --depth 30 "https://github.com/7ucardie/$repo" "$HOME/Projects/$repo"
done
open -a Safari https://example.com
sleep 8

shot() { # section, seconds to wait, folder
  section="$1"
  "$patina" "$section" ${3:+"$3"} &
  pid=$!
  sleep "$2"
  events "set frontmost of (first process whose unix id is $pid) to true"
  # The same place every time, for the clicks below.
  events "tell (first process whose unix id is $pid) to set position of window 1 to {180, 51}"
  sleep 1
  if [ "$section" = redline ]; then
    # Safari in the inspector: found by name, then every process in the table again, most memory first.
    "$mac" click 360 100
    events 'keystroke "Safari"'
    sleep 3
    "$mac" click 330 171
    sleep 1
    "$mac" click 360 100
    for _ in 1 2 3 4 5 6; do events "key code 51"; done
    "$mac" click 819 144
    sleep 6
  fi
  "$mac" move 1000 1060
  sleep 1
  # -o: no shadow. A window by its number keeps its round corners.
  screencapture -x -o -l "$("$mac" window "$pid")" "$out/$section.png"
  kill "$pid"
  wait "$pid" || true
}
shot redline 14
# GitHub's image has something in Library dated 2036, which RustDU rightly shows as "in the future". The log names it.
# Some folders there cannot be read; that is no reason to stop.
find "$HOME/Library" -newermt "$(date -v+1H '+%Y-%m-%d %H:%M:%S')" -print -exec touch -h {} + 2>/dev/null || true
shot rustdu 90 "$HOME" # half a million files
shot relay 14
shot spare 14
shot seatbelt 14
ls -l "$out"
