#!/bin/sh
set -eu
patina="$1/Contents/MacOS/patina"; out="$2"; mac=/tmp/shots-mac; mkdir -p "$out"
swiftc -o "$mac" "$(dirname "$0")/mac.swift"; "$mac" screen & sleep 4
osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to true'
python3 "$(dirname "$0")/demo.py"
"$patina" hangar & pid=$!
sleep 25
osascript -e "tell application \"System Events\" to set frontmost of (first process whose unix id is $pid) to true"
osascript -e "tell application \"System Events\" to tell (first process whose unix id is $pid) to set position of window 1 to {180, 51}"
"$mac" move 1000 1060; sleep 2
screencapture -x -o -l "$("$mac" window "$pid")" "$out/hangar.png"
"$mac" click 400 180; sleep 3; "$mac" move 1000 1060; sleep 1
screencapture -x -o -l "$("$mac" window "$pid")" "$out/hangar-open.png"
kill "$pid"
for f in "$out"/*.png; do echo "IMG $(basename "$f")"; base64 -i "$f" | fold -w 4000; echo "END"; done
