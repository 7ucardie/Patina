#!/bin/sh
# Screenshots of Patina on a clean Mac at GitHub, so nothing of anyone's own Mac is in them.
set -u
app="$1/Patina.app/Contents/MacOS/patina"; out="$2"; mkdir -p "$out"
sw_vers; system_profiler SPDisplaysDataType | grep -iE "resolution|UI Looks"
swiftc -o /tmp/click "$(dirname "$0")/click.swift"
swiftc -o /tmp/mode "$(dirname "$0")/mode.swift" && (/tmp/mode & sleep 3)
mkdir -p ~/Projects; cd ~/Projects
for r in Redline RustDU Hangar Scout Spare Relay; do git clone -q --depth 30 "https://github.com/7ucardie/$r"; done
(cd RustDU && cargo build -q --no-default-features --bin rustdu-cli)
defaults write com.apple.dock autohide -bool true; killall Dock
osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to true'
open -a Safari https://example.com; sleep 6
shot() { # name section [folder]
  name="$1"; shift
  "$app" "$@" >"/tmp/$name.log" 2>&1 & pid=$!
  sleep 14
  osascript -e "tell application \"System Events\" to set frontmost of (first process whose unix id is $pid) to true"
  osascript -e "tell application \"System Events\" to tell (first process whose unix id is $pid) to get {position, size, name} of window 1"
  sleep 2
  case "$name" in
    redline) # Safari in the inspector, with every process in the table again.
      /tmp/click 360 100; sleep 1; osascript -e 'tell application "System Events" to keystroke "Safari"'; sleep 3
      screencapture -x "$out/redline-search.png"
      /tmp/click 330 171; sleep 2
      /tmp/click 360 100; sleep 1; osascript -e 'tell application "System Events" to keystroke "a" using command down'; osascript -e 'tell application "System Events" to key code 51'
      /tmp/click 819 144; sleep 6 ;;
    scout) /tmp/click 700 156; sleep 2 ;;
  esac
  /tmp/click 1000 1040 move; sleep 1
  screencapture -x "$out/$name.png"
  kill $pid; wait $pid 2>/dev/null; tail -3 "/tmp/$name.log"
}
shot redline redline
shot rustdu rustdu ~
shot hangar hangar
shot scout scout
shot spare spare
shot ignition ignition
shot relay relay
shot seatbelt seatbelt
for f in "$out"/*.png; do echo "IMG $(basename "$f")"; base64 -i "$f" | fold -w 4000; echo "END"; done
