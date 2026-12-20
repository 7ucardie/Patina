#!/bin/sh
# Stage a scene on a throwaway Mac and take a picture of every section of Patina.
# The "agent" is a stand-in: a shell script called claude that starts a web server and fetches a
# page every few seconds. Nothing here is a real agent's doing.
set -u
out="$1"; mkdir -p "$out"; out="$(cd "$out" && pwd)"
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
log="$out/log.txt"

proj="$(sh "$here/seed.sh")"
mkdir -p "$HOME/.agentsview" "$HOME/bin"
cat > "$HOME/bin/claude" <<'AGENT'
#!/bin/sh
python3 -m http.server 8000 >/dev/null 2>&1 &
while true; do curl -s -m 5 https://example.com/ >/dev/null; sleep 3; done
AGENT
chmod +x "$HOME/bin/claude"
( cd "$proj" && nohup /bin/sh "$HOME/bin/claude" >/dev/null 2>&1 & )
sleep 3

{
  system_profiler SPDisplaysDataType | grep -iE 'resolution|display'
  ps -axo pid=,ppid=,args= | grep -E 'bin/claude|http.server|curl' | grep -v grep
  open "$root/target/app/Patina.app"; sleep 15
  pid="$(pgrep -x patina | head -1)"; echo "patina pid: $pid"
  osascript -e "tell application \"System Events\" to set frontmost of (first process whose unix id is $pid) to true" 2>&1
  osascript -e "tell application \"System Events\" to tell (first process whose unix id is $pid) to set position of window 1 to {20, 40}" 2>&1
  osascript -e "tell application \"System Events\" to tell (first process whose unix id is $pid) to set size of window 1 to {1280, 800}" 2>&1
  osascript -e "tell application \"System Events\" to tell (first process whose unix id is $pid) to get {position, size} of window 1" 2>&1
  sleep 2
  screencapture -x "$out/0-start.png" 2>&1
  n=1
  for name in redline rustdu hangar ignition spare relay scout lookout; do
    osascript -e "tell application \"System Events\" to keystroke \"$n\" using command down" 2>&1
    sleep 9
    screencapture -x "$out/$n-$name.png" 2>&1 && echo "took $n-$name"
    n=$((n + 1))
  done
  pkill -x patina; pkill -f "bin/claude"; pkill -f http.server
} > "$log" 2>&1
cat "$log"
ls -la "$out"
exit 0
