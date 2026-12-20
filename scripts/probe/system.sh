#!/bin/sh
# What macOS answers to the questions Seatbelt and Pitstop will ask, as an ordinary user, word for
# word: these become the fixtures their parsers are tested on. Only reads.
say() { printf '\n#### %s\n' "$*"; }
run() { say "$*"; "$@" 2>&1; echo "[exit $?]"; }

run sw_vers
run fdesetup status
run /usr/libexec/ApplicationFirewall/socketfilterfw --getglobalstate
run /usr/libexec/ApplicationFirewall/socketfilterfw --getstealthmode
run /usr/libexec/ApplicationFirewall/socketfilterfw --getblockall
run spctl --status
run csrutil status
run defaults read /Library/Preferences/com.apple.SoftwareUpdate
run defaults read /Library/Preferences/com.apple.commerce
run launchctl print-disabled system
say "launchctl print system/<service>, first lines"
for s in com.openssh.sshd com.apple.screensharing com.apple.smbd com.apple.RemoteDesktop.agent com.apple.AEServer; do
  echo "-- $s"; launchctl print "system/$s" 2>&1 | head -6; echo "[exit $?]"
done
run systemsetup -getremotelogin
say "listening: ssh, screen sharing, file sharing, remote management"
lsof -nP -iTCP -sTCP:LISTEN 2>&1 | head -30
run netstat -anv -p tcp
run dscl . -read /Groups/admin GroupMembership
run defaults read /Library/Preferences/com.apple.loginwindow
run sysadminctl -guestAccount status
run sysadminctl -autologin status
run defaults read com.apple.sharingd DiscoverableMode
say "remote-control and tunnel tools installed"
ls /Applications | head -60

say "brew"
brew --version; brew --prefix; brew --repository
ls -la "$(brew --cache)/api" 2>&1 | head
run brew outdated --json=v2
say "brew outdated, plain"; brew outdated 2>&1 | head -20
say "apps: Info.plist as plutil gives it"
n=0
for app in /Applications/*.app /Applications/Utilities/*.app; do
  [ -f "$app/Contents/Info.plist" ] || continue
  n=$((n + 1)); [ "$n" -gt 14 ] && break
  echo "-- $app  receipt: $([ -d "$app/Contents/_MASReceipt" ] && echo yes || echo no)"
  plutil -convert json -o - "$app/Contents/Info.plist" 2>&1 | python3 -c 'import sys,json
try:
    d=json.load(sys.stdin)
    print(json.dumps({k:d.get(k) for k in ("CFBundleIdentifier","CFBundleName","CFBundleShortVersionString","CFBundleVersion","SUFeedURL","SUPublicEDKey","LSMinimumSystemVersion") if k in d}))
except Exception as e: print("unreadable:",e)'
done
say "one Info.plist whole, as plutil -convert json prints it"
plutil -convert json -o - /Applications/Safari.app/Contents/Info.plist 2>&1 | head -c 1500; echo
say "plutil -extract"
plutil -extract CFBundleShortVersionString raw /Applications/Safari.app/Contents/Info.plist; echo "[exit $?]"
plutil -extract SUFeedURL raw /Applications/Safari.app/Contents/Info.plist; echo "[exit $?]"
say "an appcast, first lines"
feed="$(for app in /Applications/*.app; do plutil -extract SUFeedURL raw "$app/Contents/Info.plist" 2>/dev/null && break; done | head -1)"
echo "feed: $feed"; [ -n "$feed" ] && curl -sL -m 20 "$feed" | head -c 2500; echo
say "App Store lookup"
curl -s -m 20 'https://itunes.apple.com/lookup?bundleId=com.apple.dt.Xcode' | head -c 900; echo
run softwareupdate --list
exit 0
